use iloader_core::{
    account::{Account, CertificateInfo},
    error::WasmError,
};
use isideload::{
    anisette::AnisetteClientInfo,
    anisette::remote_v3::RemoteV3AnisetteProvider,
    auth::{
        apple_account::{TwoFactorCallbackParams, TwoFactorCallbackResponse},
        builder::AppleAccountBuilder,
    },
    dev::{certificates::DevelopmentCertificate, developer_session::DeveloperSession},
    sideload::{
        SideloaderBuilder,
        builder::{ExtensionsBehavior, ExtensionsBehaviorSelection, MaxCertsBehavior},
    },
    util::{
        callbacks::{ExtensionsBehaviorCallbackBox, MaxCertsCallbackBox},
        storage::SideloadingStorage,
    },
};
use rootcause::prelude::*;
use std::sync::Mutex;
use wasm_bindgen::prelude::*;

use crate::{SIDELOADER, local_storage::LocalStorage};

#[wasm_bindgen]
pub async fn login(
    email: String,
    password: String,
    anisette_server: String,
    two_factor_callback: js_sys::Function,
    max_certs_callback: js_sys::Function,
) -> Result<(), WasmError> {
    let storage = Box::new(LocalStorage::new()?);
    let anisette_url = if !anisette_server.starts_with("http") {
        format!("https://{}", anisette_server)
    } else {
        anisette_server
    };
    let anisette_provider = RemoteV3AnisetteProvider::default()?
        .set_websocket_proxy(Some("https://worker.nabdev.workers.dev/?url=".into()))?
        .set_storage(storage.clone())
        .set_client_info_override(Some(AnisetteClientInfo {
            client_info:
                "<Mac15,7> <macOS;27.0;26A5378j> <com.apple.AuthKit/1 (com.apple.akd/1.0)>"
                    .to_string(),
            user_agent: "akd/1.0 CFNetwork/811.5.4".to_string(),
        }))
        .set_url(&anisette_url);
    let mut account = AppleAccountBuilder::new(&email)
        .anisette_provider(anisette_provider)
        .proxy_url(Some("https://worker.nabdev.workers.dev/?url=".into()))
        // ignore error about futures being sent between threads, it doesn't happen when compiling for wasm
        .login(
            &password,
            async |params: TwoFactorCallbackParams| -> Result<TwoFactorCallbackResponse, Report> {
                let promise: js_sys::Promise = two_factor_callback
                    .call1(&JsValue::NULL, &serde_wasm_bindgen::to_value(&params)?)
                    .map_err(|e| report!("{:?}", e).context("Failed to send 2FA code to frontend"))?
                    .dyn_into()
                    .map_err(|e| report!("{:?}", e).context("Failed to get 2FA code promise"))?;

                let value = wasm_bindgen_futures::JsFuture::from(promise)
                    .await
                    .map_err(|e| {
                        report!("{:?}", e).context("Failed to await sending 2FA code to frontend")
                    })?;
                Ok(serde_wasm_bindgen::from_value::<TwoFactorCallbackResponse>(
                    value,
                )?)
            },
        )
        .await?;
    let dev_session = DeveloperSession::from_account(&mut account).await?;

    let max_certs: MaxCertsCallbackBox = Box::new(move |params: Vec<DevelopmentCertificate>| {
        let max_certs_callback = max_certs_callback.clone();

        Box::pin(async move {
            let cert_infos: Vec<CertificateInfo> = params
                .iter()
                .map(|cert| CertificateInfo {
                    name: cert.name.clone(),
                    certificate_id: cert.certificate_id.clone(),
                    serial_number: cert.serial_number.clone(),
                    machine_name: cert.machine_name.clone(),
                    machine_id: cert.machine_id.clone(),
                })
                .collect();

            let promise: js_sys::Promise = max_certs_callback
                .call1(&JsValue::NULL, &serde_wasm_bindgen::to_value(&cert_infos)?)
                .map_err(|e| report!("{:?}", e).context("Failed to send 2FA code to frontend"))?
                .dyn_into()
                .map_err(|e| report!("{:?}", e).context("Failed to get 2FA code promise"))?;

            let value = wasm_bindgen_futures::JsFuture::from(promise)
                .await
                .map_err(|e| {
                    report!("{:?}", e).context("Failed to await sending 2FA code to frontend")
                })?;
            Ok(serde_wasm_bindgen::from_value::<Option<Vec<String>>>(
                value,
            )?)
        })
    });

    let extensions_callback: ExtensionsBehaviorCallbackBox = Box::new(move |_| {
        Box::pin(async move {
            let browser_store = LocalStorage::new()?;
            let raw_json = browser_store.retrieve("preferences.json");
            let json = serde_json::from_str::<serde_json::Value>(
                &raw_json.unwrap_or_default().unwrap_or_default(),
            )
            .unwrap_or_default();
            match json.get("extensionBehavior") {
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
        .storage(storage)
        .max_certs_behavior(MaxCertsBehavior::Prompt(max_certs))
        .extensions_behavior(ExtensionsBehaviorSelection::Prompt(extensions_callback))
        .build();

    let sideloader_mutex = SIDELOADER.get_or_init(|| Mutex::new(None));
    *sideloader_mutex.lock().unwrap() = Some((sideloader, Account::from_account(&account)?));

    Ok(())
}

#[wasm_bindgen]
pub async fn logged_in_as() -> Result<Option<Account>, WasmError> {
    let sideloader_mutex = SIDELOADER.get_or_init(|| Mutex::new(None));
    let sideloader = sideloader_mutex.lock().unwrap();
    if let Some((_, account)) = sideloader.as_ref() {
        Ok(Some(account.clone()))
    } else {
        Ok(None)
    }
}

#[wasm_bindgen]
pub fn logout() -> Result<(), WasmError> {
    let sideloader_mutex = SIDELOADER.get_or_init(|| Mutex::new(None));
    let mut sideloader_lock = sideloader_mutex.lock().unwrap();
    *sideloader_lock = None;
    Ok(())
}
