use std::time::Duration;

use idevice::{rsd::RsdHandshake, tcp::handle::AdapterHandle};
use iloader_core::{
    account::{Account, CertificateInfo},
    device::DeviceInfoWithPairing,
    error::AppError,
};
use isideload::{
    anisette::remote_v3::{ANISETTE_STATE_KEY, RemoteV3AnisetteProvider},
    auth::{
        apple_account::{TwoFactorCallbackParams, TwoFactorCallbackResponse},
        builder::AppleAccountBuilder,
    },
    dev::{certificates::DevelopmentCertificate, developer_session::DeveloperSession},
    sideload::{
        SideloaderBuilder,
        builder::{ExtensionsBehavior, ExtensionsBehaviorSelection, MaxCertsBehavior},
        sideloader::Sideloader,
    },
    util::callbacks::{ExtensionsBehaviorCallbackBox, MaxCertsCallbackBox},
};
use keyring::Entry;
use rootcause::prelude::*;
use serde_json::Value;
use tauri::{AppHandle, Emitter, Listener, Manager, State, async_runtime::Mutex};
use tauri_plugin_store::StoreExt;

pub mod app_op_helpers;
pub mod app_ops;
pub mod device;
pub mod logging;
pub mod operation;
pub mod pairing;
pub mod secure_storage;
pub mod wireless_pairing;
pub mod zip;
pub type DeviceMutex = Mutex<Option<DeviceInfoWithPairing>>;
pub type WirelessDeviceMutex = Mutex<Option<(AdapterHandle, RsdHandshake)>>;
pub type CancelMutex = Mutex<Option<CancellationToken>>;
pub type SideloaderMutex = Mutex<
    Option<(
        Sideloader<MaxCertsCallbackBox, ExtensionsBehaviorCallbackBox>,
        Account,
    )>,
>;

use device::{get_devices, select_device};
use tokio_util::sync::CancellationToken;
use tracing_subscriber::{Layer, Registry, fmt, layer::SubscriberExt, util::SubscriberInitExt};

use crate::{
    app_ops::{export_operation, import_operation, sideload_operation},
    device::get_selected_device,
    pairing::{delete_stored_pairing, installed_pairing_apps, place_pairing_cmd},
    secure_storage::create_sideloading_storage,
    wireless_pairing::{
        connect_new_wireless, list_wireless_devices, reconnect_wireless_device,
        reset_wireless_pairing,
    },
};

#[tauri::command]
async fn login(
    window: tauri::Window,
    app: tauri::AppHandle,
    sideloader_state: State<'_, SideloaderMutex>,
    email: String,
    password: Option<String>,
    anisette_server: String,
    store_credentials: bool,
) -> Result<(), AppError> {
    let password = match password {
        Some(p) => p,
        None => {
            let pass_entry = Entry::new("iloader", &email).map_err(|e| {
                AppError::KeyringWithMessage(
                    "Failed to create keyring entry for credentials".to_string(),
                    e.to_string(),
                )
            })?;
            pass_entry.get_password().map_err(|e| {
                AppError::KeyringWithMessage("Failed to get credentials".to_string(), e.to_string())
            })?
        }
    };
    let tfa_closure = {
        async |params: TwoFactorCallbackParams| -> Result<TwoFactorCallbackResponse, Report> {
            let window = window.clone();
            window
                .emit("2fa-required", params)
                .context("Failed to emit 2fa-required event")?;

            let (tx, rx) = std::sync::mpsc::channel::<TwoFactorCallbackResponse>();
            let handler_id = window.listen("2fa-recieved", move |event| {
                let code: TwoFactorCallbackResponse = serde_json::from_str(event.payload())
                    .expect("Failed to deserialize 2FA response");
                let _ = tx.send(code);
            });

            let response = rx
                .recv_timeout(Duration::from_secs(120))
                .context("Failed to receive 2FA response")?;
            window.unlisten(handler_id);

            Ok(response)
        }
    };

    let anisette_url = if !anisette_server.starts_with("http") {
        format!("https://{}", anisette_server)
    } else {
        anisette_server
    };

    let anisette_provider = RemoteV3AnisetteProvider::default_provider()?.set_url(&anisette_url);

    let mut account = AppleAccountBuilder::new(&email)
        .anisette_provider(anisette_provider)
        .login(&password, tfa_closure)
        .await?;

    let dev_session = DeveloperSession::from_account(&mut account).await?;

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

    let app_clone = app.clone();
    let extensions_callback: ExtensionsBehaviorCallbackBox = Box::new(move |_| {
        let app_clone = app.clone();
        Box::pin(async move {
            let store = app_clone.store("preferences.json")?;
            match store.get("extensionBehavior") {
                Some(serde_json::Value::String(s)) => match s.as_str() {
                    "reuse_main" => Ok(ExtensionsBehavior::ReuseMain),
                    "register_all" => Ok(ExtensionsBehavior::RegisterAll),
                    _ => Err(report!(
                        "Invalid string for extensionBehavior in preferences.json"
                    )),
                },
                Some(_) => Err(report!(
                    "Invalid value for extensionBehavior in preferences.json"
                )),
                None => Ok(ExtensionsBehavior::ReuseMain),
            }
        })
    });

    let sideloader = SideloaderBuilder::new(dev_session, email.to_lowercase())
        .machine_name("iloader".into())
        // TODO: Prompt
        .extensions_behavior(ExtensionsBehaviorSelection::Prompt(extensions_callback))
        .max_certs_behavior(MaxCertsBehavior::Prompt(max_certs_callback))
        .build();

    *sideloader_state.lock().await = Some((sideloader, Account::from_account(&account)?));
    if store_credentials {
        let pass_entry = Entry::new("iloader", &email).map_err(|e| {
            AppError::KeyringWithMessage(
                "Failed to create entry for credentials".into(),
                e.to_string(),
            )
        })?;
        pass_entry.set_password(&password).map_err(|e| {
            AppError::KeyringWithMessage("Failed to save credentials".into(), e.to_string())
        })?;
        let store = app_clone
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
    Ok(())
}

#[tauri::command]
fn delete_account(handle: AppHandle, email: String) -> Result<(), AppError> {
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
async fn logged_in_as(
    sideloader_state: State<'_, SideloaderMutex>,
) -> Result<Option<Account>, AppError> {
    let sideloader_lock = sideloader_state.lock().await;
    Ok(sideloader_lock.as_ref().map(|(_, account)| account.clone()))
}

#[tauri::command]
async fn logout(sideloader_state: State<'_, SideloaderMutex>) -> Result<(), AppError> {
    let mut sideloader_lock = sideloader_state.lock().await;
    *sideloader_lock = None;
    Ok(())
}

#[tauri::command]
async fn get_certificates(
    sideloader_state: State<'_, SideloaderMutex>,
) -> Result<Vec<CertificateInfo>, AppError> {
    let mut sideloader_lock = sideloader_state.lock().await;

    let (sideloader, _) = sideloader_lock
        .as_mut()
        .ok_or_else(|| AppError::NotLoggedIn)?;

    iloader_core::account::get_certificates(sideloader).await
}

#[tauri::command]
async fn revoke_certificate(
    sideloader_state: State<'_, SideloaderMutex>,
    serial_number: String,
) -> Result<(), AppError> {
    let mut sideloader_lock = sideloader_state.lock().await;
    let (sideloader, _) = sideloader_lock
        .as_mut()
        .ok_or_else(|| AppError::NotLoggedIn)?;

    iloader_core::account::revoke_certificate(serial_number, sideloader).await
}

#[tauri::command]
fn reset_anisette_state(
    app: AppHandle, // sideloader_state: State<'_, SideloaderMutex>,
) -> Result<bool, AppError> {
    // I failed to consider when designing the api like this that it would require you to be signed in...
    // maybe i should try thinking ahead
    // let mut sideloader = SideloaderGuard::take(&sideloader_state)?;
    // let provider_guard = sideloader
    //     .get_mut()
    //     .get_dev_session()
    //     .get_anisette_provider();
    // let provider = provider_guard.read().await;
    // let res = provider.reset_anisette_state()?;

    let storage = create_sideloading_storage(&app)?;
    let res = storage.delete(ANISETTE_STATE_KEY)?;
    Ok(res)
}

#[tauri::command]
async fn cancel_pairing(cancel_state: State<'_, CancelMutex>) -> Result<(), AppError> {
    let mut guard = cancel_state.lock().await;
    if let Some(token) = guard.take() {
        token.cancel();
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            app.manage(DeviceMutex::new(None));
            app.manage(SideloaderMutex::new(None));
            app.manage(CancelMutex::new(None));
            app.manage(WirelessDeviceMutex::new(None));

            let log_dir = app
                .path()
                .app_data_dir()
                .expect("failed to get app data dir")
                .join("logs");

            std::fs::create_dir_all(&log_dir).ok();

            let file_appender = tracing_appender::rolling::RollingFileAppender::builder()
                .rotation(tracing_appender::rolling::Rotation::DAILY)
                .filename_prefix("iloader")
                .filename_suffix("log")
                .max_log_files(2)
                .build(&log_dir)
                .expect("failed to create log file appender");

            let file_layer = fmt::layer()
                .with_writer(file_appender)
                .with_target(true)
                .with_ansi(false)
                .with_filter(tracing_subscriber::filter::LevelFilter::DEBUG);

            let tauri_layer = logging::TauriLoggingLayer::new(app.handle().clone())
                .with_filter(tracing_subscriber::filter::LevelFilter::DEBUG);

            Registry::default()
                .with(file_layer)
                .with(tauri_layer)
                .init();

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_devices,
            login,
            logged_in_as,
            export_operation,
            select_device,
            get_selected_device,
            get_certificates,
            revoke_certificate,
            installed_pairing_apps,
            cancel_pairing,
            import_operation,
            place_pairing_cmd,
            delete_stored_pairing,
            logout,
            connect_new_wireless,
            list_wireless_devices,
            reconnect_wireless_device,
            sideload_operation,
            delete_account,
            reset_wireless_pairing,
            reset_anisette_state
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
