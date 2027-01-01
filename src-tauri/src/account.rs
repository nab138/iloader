use futures::FutureExt;
use isideload::{
    anisette::{
        AnisetteClientInfo,
        remote_v3::{ANISETTE_STATE_KEY, RemoteV3AnisetteProvider},
    },
    auth::apple_account::{AppleAccount, TwoFactorCallbackParams, TwoFactorCallbackResponse},
    dev::{
        app_ids::{AppIdsApi, ListAppIdsResponse},
        certificates::{CertificatesApi, DevelopmentCertificate},
        developer_session::DeveloperSession,
        teams::{DeveloperTeam, TeamsApi},
    },
    sideload::{
        SideloaderBuilder,
        builder::{ExtensionsBehavior, ExtensionsBehaviorSelection, MaxCertsBehavior},
        sideloader::Sideloader,
    },
    util::callbacks::{ExtensionsBehaviorCallbackBox, MaxCertsCallbackBox},
};
use keyring::Entry;
use rootcause::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Listener, State, Window};
use tauri_plugin_store::StoreExt;
use tokio::sync::{MappedMutexGuard, Mutex, MutexGuard};
use tracing::debug;

use crate::{error::AppError, secure_storage::create_sideloading_storage};

type AppSideloader = Sideloader<MaxCertsCallbackBox, ExtensionsBehaviorCallbackBox>;

#[derive(Default)]
pub struct AccountState(Mutex<Option<Account>>);

impl AccountState {
    fn lock(&self) -> Result<MutexGuard<'_, Option<Account>>, AppError> {
        self.0
            .try_lock()
            .map_err(|_| AppError::Misc("Another account operation is in progress".into()))
    }

    pub fn active(&self) -> Result<MappedMutexGuard<'_, Account>, AppError> {
        MutexGuard::try_map(self.lock()?, Option::as_mut).map_err(|_| AppError::NotLoggedIn)
    }
}

pub struct Account {
    sideloader: AppSideloader,
    teams: DeveloperTeams,
}

struct DeveloperTeams {
    available: Vec<DeveloperTeam>,
    selected: Option<usize>,
}

impl DeveloperTeams {
    fn new(available: Vec<DeveloperTeam>, saved_id: Option<&str>) -> Result<Self, AppError> {
        if available.is_empty() {
            return Err(AppError::Developer("No developer teams available".into()));
        }
        // Never silently switch to another team if the saved membership has disappeared.
        let selected = match saved_id {
            Some(id) => available.iter().position(|team| team.team_id == id),
            None => (available.len() == 1).then_some(0),
        };
        Ok(Self {
            available,
            selected,
        })
    }

    fn select(&mut self, id: &str) -> Result<(), AppError> {
        let index = self
            .available
            .iter()
            .position(|team| team.team_id == id)
            .ok_or_else(|| AppError::Developer("Unknown developer team".into()))?;
        self.selected = Some(index);
        Ok(())
    }

    fn current(&self) -> Result<&DeveloperTeam, AppError> {
        self.selected
            .and_then(|i| self.available.get(i))
            .ok_or_else(|| AppError::Developer("Select a developer team first".into()))
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountInfo {
    email: String,
    teams: Vec<TeamInfo>,
    team_id: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TeamInfo {
    team_id: String,
    name: Option<String>,
    team_type: Option<String>,
}

impl Account {
    pub fn signer(&mut self) -> Result<(&mut AppSideloader, &DeveloperTeam), AppError> {
        Ok((&mut self.sideloader, self.teams.current()?))
    }

    fn info(&self) -> AccountInfo {
        AccountInfo {
            email: self.sideloader.get_email().to_string(),
            teams: self
                .teams
                .available
                .iter()
                .map(|team| TeamInfo {
                    team_id: team.team_id.clone(),
                    name: team.name.clone(),
                    team_type: team.r#type.clone(),
                })
                .collect(),
            team_id: self.teams.current().ok().map(|team| team.team_id.clone()),
        }
    }
}

fn team_key(email: &str) -> String {
    format!("team:{}", email.to_lowercase())
}

#[tauri::command]
pub async fn login_new(
    handle: AppHandle,
    window: Window,
    state: State<'_, AccountState>,
    email: String,
    password: String,
    anisette_server: String,
    save_credentials: bool,
) -> Result<(), AppError> {
    let mut session = state.lock()?;
    let account = login(&handle, window, &email, &password, anisette_server).await?;

    if save_credentials {
        let pass_entry = Entry::new("iloader", &email).map_err(|e| {
            AppError::KeyringWithMessage(
                "Failed to create entry for credentials".into(),
                e.to_string(),
            )
        })?;
        if pass_entry.get_password().ok().as_deref() != Some(password.as_str()) {
            pass_entry.set_password(&password).map_err(|e| {
                AppError::KeyringWithMessage("Failed to save credentials".into(), e.to_string())
            })?;
        }
        let store = handle
            .store("data.json")
            .map_err(|e| AppError::Misc(format!("Failed to get store: {:?}", e)))?;
        let mut existing_ids = store
            .get("ids")
            .unwrap_or_else(|| Value::Array(vec![]))
            .as_array()
            .cloned()
            .unwrap_or_else(std::vec::Vec::new);
        let value = Value::String(email.clone());
        if !existing_ids.contains(&value) {
            existing_ids.push(value);
        }
        store.set("ids", Value::Array(existing_ids));
    }
    *session = Some(account);
    Ok(())
}

#[tauri::command]
pub async fn login_stored(
    handle: AppHandle,
    window: Window,
    email: String,
    anisette_server: String,
    state: State<'_, AccountState>,
) -> Result<(), AppError> {
    let pass_entry = Entry::new("iloader", &email).map_err(|e| {
        AppError::KeyringWithMessage(
            "Failed to create keyring entry for credentials".to_string(),
            e.to_string(),
        )
    })?;
    let password = pass_entry.get_password().map_err(|e| {
        AppError::KeyringWithMessage("Failed to get credentials".to_string(), e.to_string())
    })?;
    let mut session = state.lock()?;
    *session = Some(login(&handle, window, &email, &password, anisette_server).await?);

    Ok(())
}

#[tauri::command]
pub fn delete_account(handle: AppHandle, email: String) -> Result<(), AppError> {
    let store = handle
        .store("data.json")
        .map_err(|e| AppError::Misc(format!("Failed to get store: {:?}", e)))?;
    let mut existing_ids = store
        .get("ids")
        .unwrap_or_else(|| Value::Array(vec![]))
        .as_array()
        .cloned()
        .unwrap_or_else(std::vec::Vec::new);
    existing_ids.retain(|v| v.as_str().is_none_or(|s| s != email));
    store.set("ids", Value::Array(existing_ids));
    store.delete(team_key(&email));
    let pass_entry = Entry::new("iloader", &email).map_err(|e| {
        AppError::KeyringWithMessage(
            "Failed to create keyring entry for credentials".into(),
            e.to_string(),
        )
    })?;
    pass_entry.delete_credential().map_err(|e| {
        AppError::KeyringWithMessage("Failed to delete credentials".into(), e.to_string())
    })?;
    Ok(())
}

#[tauri::command]
pub async fn logged_in_as(state: State<'_, AccountState>) -> Result<Option<AccountInfo>, AppError> {
    Ok(state.0.lock().await.as_ref().map(Account::info))
}

#[tauri::command]
pub fn select_team(
    handle: AppHandle,
    state: State<'_, AccountState>,
    team_id: String,
) -> Result<AccountInfo, AppError> {
    let mut account = state.active()?;
    let store = handle
        .store("data.json")
        .map_err(|e| AppError::Misc(format!("Failed to get store: {e:?}")))?;
    account.teams.select(&team_id)?;
    let email = account.sideloader.get_email();
    // Do not persist a new identifier for a session-only login.
    if let Some(Value::Array(ids)) = store.get("ids")
        && ids
            .iter()
            .any(|id| id.as_str().is_some_and(|s| s.to_lowercase() == email))
    {
        store.set(team_key(email), team_id);
    }
    Ok(account.info())
}

#[tauri::command]
pub fn invalidate_account(state: State<'_, AccountState>) -> Result<(), AppError> {
    *state.lock()? = None;
    Ok(())
}

#[tauri::command]
pub fn reset_anisette_state(app: AppHandle) -> Result<bool, AppError> {
    let storage = create_sideloading_storage(&app)?;
    let res = storage.delete(ANISETTE_STATE_KEY)?;
    Ok(res)
}

async fn login(
    app: &AppHandle,
    window: Window,
    email: &str,
    password: &str,
    anisette_server: String,
) -> Result<Account, AppError> {
    let tfa_closure = {
        let window_clone = window.clone();
        move |params: TwoFactorCallbackParams| {
            let window_clone = window_clone.clone();

            async move {
                window_clone
                    .emit("2fa-required", params)
                    .context("Failed to emit 2fa-required event")?;

                let (tx, rx) = std::sync::mpsc::channel::<String>();
                let handler_id = window_clone.listen("2fa-recieved", move |event| {
                    let code = event.payload();
                    let _ = tx.send(code.to_string());
                });

                let result = rx.recv_timeout(Duration::from_secs(120))?;
                window_clone.unlisten(handler_id);

                let code = result.trim_matches('"').to_string();
                Ok(TwoFactorCallbackResponse::SubmitCode(code))
            }
            .boxed()
        }
    };

    let anisette_url = if !anisette_server.starts_with("http") {
        format!("https://{}", anisette_server)
    } else {
        anisette_server
    };

    let mut account = AppleAccount::builder(&email.to_lowercase())
        .anisette_provider(
            RemoteV3AnisetteProvider::default_provider()?
                .set_serial_number("0".to_string())
                .set_storage(create_sideloading_storage(app)?)
                // just temporary while waiting for the anisette servers to start reporting this
                .set_client_info_override(Some(AnisetteClientInfo {
                    client_info:
                        "<MacBookPro17,1> <Mac OS X;27.2.1;26B131> <com.apple.AuthKit/1 (com.apple.akd/1.0)>"
                            .to_string(),
                    user_agent: "akd/1.0 CFNetwork/3896.200.61 Darwin/27.2.0".to_string(),
                }))
                .set_url(&anisette_url),
        )
        .login(password, Box::new(tfa_closure))
        .await?;

    debug!("Logged in");

    let mut dev_session = DeveloperSession::from_account(&mut account).await?;
    let saved_team = app
        .store("data.json")
        .map_err(|e| AppError::Misc(format!("Failed to get store: {e:?}")))?
        .get(team_key(email));
    let teams = DeveloperTeams::new(
        dev_session.list_teams().await?,
        saved_team.as_ref().and_then(Value::as_str),
    )?;

    debug!("Created developer session");

    let max_certs_callback: MaxCertsCallbackBox =
        Box::new(move |certs: Vec<DevelopmentCertificate>| {
            let window_clone = window.clone();
            Box::pin(async move {
                let cert_infos: Vec<CertificateInfo> = certs
                    .iter()
                    .map(|cert| CertificateInfo {
                        name: cert.name.clone(),
                        certificate_id: cert.certificate_id.clone(),
                        serial_number: cert.serial_number.clone(),
                        machine_name: cert.machine_name.clone(),
                        machine_id: cert.machine_id.clone(),
                    })
                    .collect();
                window_clone.emit("max-certs-reached", cert_infos)?;

                let (tx, rx) = std::sync::mpsc::channel::<Option<Vec<String>>>();
                let handler_id = window_clone.listen("max-certs-response", move |event| {
                    let certs = event.payload();
                    let certs = serde_json::from_str::<Option<Vec<String>>>(certs).unwrap_or(None);
                    let _ = tx.send(certs);
                });

                let result = rx.recv_timeout(Duration::from_secs(300));
                window_clone.unlisten(handler_id);
                Ok(result?)
            })
        });

    let sideloader = SideloaderBuilder::new(dev_session, email.to_lowercase())
        .machine_name("iloader".into())
        .storage(create_sideloading_storage(app)?)
        .extensions_behavior(ExtensionsBehaviorSelection::Fixed(
            ExtensionsBehavior::ReuseMain,
        ))
        .max_certs_behavior(MaxCertsBehavior::Prompt(max_certs_callback))
        .build();

    debug!("Built sideloader");

    Ok(Account { sideloader, teams })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CertificateInfo {
    pub name: Option<String>,
    pub certificate_id: Option<String>,
    pub serial_number: Option<String>,
    pub machine_name: Option<String>,
    pub machine_id: Option<String>,
}

#[tauri::command]
pub async fn get_certificates(
    state: State<'_, AccountState>,
) -> Result<Vec<CertificateInfo>, AppError> {
    let mut account = state.active()?;
    let (sideloader, team) = account.signer()?;
    let dev_session = sideloader.get_dev_session();

    let certificates = dev_session.list_all_development_certs(team, None).await?;

    Ok(certificates
        .into_iter()
        .map(|cert| CertificateInfo {
            name: cert.name,
            certificate_id: cert.certificate_id,
            serial_number: cert.serial_number,
            machine_name: cert.machine_name,
            machine_id: cert.machine_id,
        })
        .collect())
}

#[tauri::command]
pub async fn revoke_certificate(
    serial_number: String,
    state: State<'_, AccountState>,
) -> Result<(), AppError> {
    let mut account = state.active()?;
    let (sideloader, team) = account.signer()?;
    let dev_session = sideloader.get_dev_session();

    dev_session
        .revoke_development_cert(team, &serial_number, None)
        .await?;

    Ok(())
}

#[tauri::command]
pub async fn list_app_ids(state: State<'_, AccountState>) -> Result<ListAppIdsResponse, AppError> {
    let mut account = state.active()?;
    let (sideloader, team) = account.signer()?;
    let dev_session = sideloader.get_dev_session();

    let response = dev_session.list_app_ids(team, None).await?;

    Ok(response.clone())
}

#[tauri::command]
pub async fn delete_app_id(
    app_id_id: String,
    state: State<'_, AccountState>,
) -> Result<(), AppError> {
    let mut account = state.active()?;
    let (sideloader, team) = account.signer()?;
    let dev_session = sideloader.get_dev_session();

    dev_session.delete_app_id(team, &app_id_id, None).await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn team(id: &str) -> DeveloperTeam {
        DeveloperTeam {
            team_id: id.into(),
            name: None,
            r#type: None,
            status: None,
        }
    }

    #[test]
    fn one_team_is_automatic_but_a_missing_membership_is_not() {
        assert!(DeveloperTeams::new(vec![], None).is_err());
        let only = DeveloperTeams::new(vec![team("personal")], None).unwrap();
        assert_eq!(only.current().unwrap().team_id, "personal");
        let stale = DeveloperTeams::new(vec![team("org")], Some("personal")).unwrap();
        assert!(stale.current().is_err());
    }

    #[test]
    fn organization_first_requires_a_choice_and_allows_switching() {
        let mut teams = DeveloperTeams::new(vec![team("org"), team("personal")], None).unwrap();
        assert!(teams.current().is_err());
        teams.select("personal").unwrap();
        assert_eq!(teams.current().unwrap().team_id, "personal");
        assert!(teams.select("unknown").is_err());
        assert_eq!(teams.current().unwrap().team_id, "personal");
        teams.select("org").unwrap();
        assert_eq!(teams.current().unwrap().team_id, "org");
    }

    #[test]
    fn saved_choice_is_account_specific_and_independent_of_order() {
        assert_eq!(team_key("A@example.com"), team_key("a@example.com"));
        assert_ne!(team_key("a@example.com"), team_key("b@example.com"));
        for available in [
            vec![team("org"), team("personal")],
            vec![team("personal"), team("org")],
        ] {
            let teams = DeveloperTeams::new(available, Some("personal")).unwrap();
            assert_eq!(teams.current().unwrap().team_id, "personal");
        }
    }
}
