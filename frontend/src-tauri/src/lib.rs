use std::{path::PathBuf, time::Duration};

use futures::StreamExt;
use idevice::{
    IdeviceService, house_arrest::HouseArrestClient, installation_proxy::InstallationProxyClient,
    rsd::RsdHandshake, tcp::handle::AdapterHandle,
};
use iloader_core::{
    account::{Account, CertificateInfo},
    device::DeviceInfoWithPairing,
    error::AppError,
    operation::Operation,
    place_pairing::{get_sidestore_info, place_file},
    sideload::{get_download_url, sign_and_install_app, sign_and_install_app_rsd, sign_app},
};
use isideload::{
    anisette::remote_v3::RemoteV3AnisetteProvider,
    auth::{
        apple_account::{TwoFactorCallbackParams, TwoFactorCallbackResponse},
        builder::AppleAccountBuilder,
    },
    dev::{certificates::DevelopmentCertificate, developer_session::DeveloperSession},
    sideload::{SideloaderBuilder, builder::MaxCertsBehavior, sideloader::Sideloader},
    util::callbacks::MaxCertsCallbackBox,
};
use rootcause::prelude::*;
use tauri::{AppHandle, Emitter, Listener, Manager, State, Window, async_runtime::Mutex};

pub mod device;
pub mod logging;
pub mod operation;
pub mod pairing;
pub mod wireless_pairing;
pub mod zip;
pub type DeviceMutex = Mutex<Option<DeviceInfoWithPairing>>;
pub type WirelessDeviceMutex = Mutex<Option<(AdapterHandle, RsdHandshake)>>;
pub type CancelMutex = Mutex<Option<CancellationToken>>;
pub type SideloaderMutex = Mutex<Option<(Sideloader<MaxCertsCallbackBox>, Account)>>;

use device::{get_devices, select_device};
use operation::TauriOperationUpdateEmitter;
use tauri_plugin_dialog::DialogExt;
use tokio_util::sync::CancellationToken;
use tracing_subscriber::{Layer, Registry, fmt, layer::SubscriberExt, util::SubscriberInitExt};

use crate::{
    device::{get_provider, get_selected_device},
    pairing::{delete_stored_pairing, installed_pairing_apps, place_pairing_cmd},
    wireless_pairing::{connect_new_wireless, list_wireless_devices, reconnect_wireless_device},
};

#[tauri::command]
async fn login(
    window: tauri::Window,
    sideloader_state: State<'_, SideloaderMutex>,
    email: String,
    password: String,
    anisette_server: String,
) -> Result<(), AppError> {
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

    let anisette_provider = RemoteV3AnisetteProvider::default()?.set_url(&anisette_url);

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

    let sideloader = SideloaderBuilder::new(dev_session, email.to_lowercase())
        .machine_name("iloader".into())
        .max_certs_behavior(MaxCertsBehavior::Prompt(max_certs_callback))
        .build();

    *sideloader_state.lock().await = Some((sideloader, Account::from_account(&account)?));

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
async fn install_sidestore_operation(
    window: Window,
    sideloader_state: State<'_, SideloaderMutex>,
    device_state: State<'_, DeviceMutex>,
    wireless_device_state: State<'_, WirelessDeviceMutex>,
    nightly: bool,
    live_container: bool,
) -> Result<(), AppError> {
    let emitter = TauriOperationUpdateEmitter::new(&window);
    let op = Operation::new("install_sidestore".to_string(), &emitter);
    let temp_file_path = download_internal(&op, live_container, nightly).await?;
    op.move_on("download", "sign")?;
    install_app_internal(
        sideloader_state,
        &device_state,
        &wireless_device_state,
        &op,
        temp_file_path,
    )
    .await?;
    op.start("pairing")?;

    let device_lock = device_state.lock().await;

    let device = op.fail_if_err(
        "pairing",
        device_lock
            .as_ref()
            .ok_or_else(|| AppError::Misc("No device provider available".into())),
    )?;

    let mut proxy = op.fail_if_err(
        "pairing",
        if let Some((adapter, handshake)) = wireless_device_state.lock().await.as_mut() {
            handshake.connect::<InstallationProxyClient>(adapter).await
        } else {
            let provider = op.fail_if_err("pairing", get_provider(&device.info).await)?;

            InstallationProxyClient::connect(&provider).await
        }
        .map_err(|e| {
            AppError::DeviceComsWithMessage(
                "Failed to connect to installation proxy".into(),
                e.to_string(),
            )
        }),
    )?;

    let sidestore_info = op.fail_if_err(
        "pairing",
        get_sidestore_info(&mut proxy, live_container).await,
    )?;

    if let Some(info) = sidestore_info {
        let house_arrest = op.fail_if_err(
            "pairing",
            if let Some((adapter, handshake)) = wireless_device_state.lock().await.as_mut() {
                handshake.connect::<HouseArrestClient>(adapter).await
            } else {
                let provider = op.fail_if_err("pairing", get_provider(&device.info).await)?;

                HouseArrestClient::connect(&provider).await
            }
            .map_err(|e| {
                AppError::DeviceComsWithMessage(
                    "Failed to connect to house arrest".into(),
                    e.to_string(),
                )
            }),
        )?;
        op.fail_if_err(
            "pairing",
            place_file(&device.pairing, house_arrest, info.bundle_id, info.path).await,
        )?;
    } else {
        return op.fail(
            "pairing",
            AppError::HouseArrest(
                "SideStore's not found".into(),
                "The device did not report SideStore's bundle ID as installed".into(),
            ),
        );
    }

    op.complete("pairing")?;

    Ok(())
}

#[tauri::command]
async fn export_sidestore_operation(
    window: Window,
    sideloader_state: State<'_, SideloaderMutex>,
    nightly: bool,
    live_container: bool,
    app: AppHandle,
) -> Result<(), AppError> {
    let emitter = TauriOperationUpdateEmitter::new(&window);
    let op = Operation::new("export".to_string(), &emitter);
    let temp_file_path = download_internal(&op, live_container, nightly).await?;
    op.move_on("download", "sign")?;
    let mut sideloader_lock = sideloader_state.lock().await;

    let (sideloader, _) = op.fail_if_err(
        "sign",
        sideloader_lock
            .as_mut()
            .ok_or_else(|| AppError::Misc("Not logged in".into())),
    )?;

    let app_path = sign_app(&op, sideloader, temp_file_path, || async {}).await?;

    op.move_on("sign", "export")?;

    let payload_path = op.fail_if_err(
        "export",
        app_path
            .parent()
            .ok_or_else(|| AppError::Misc("Failed to get Payload directory".into())),
    )?;

    let payload_parent = op.fail_if_err(
        "export",
        payload_path
            .parent()
            .ok_or_else(|| AppError::Misc("Failed to get Payload parent directory".into())),
    )?;

    let bytes = op.fail_if_err(
        "export",
        zip::zip_dir(&payload_parent).map_err(|e| AppError::from(e)),
    )?;

    let path = app
        .dialog()
        .file()
        .add_filter("iOS App Store Package (.ipa)", &["ipa"])
        .blocking_save_file()
        .ok_or(AppError::Misc("No file selected".into()))?;

    std::fs::write(
        path.as_path()
            .ok_or(AppError::Misc("Invalid file selected".into()))?,
        bytes,
    )
    .map_err(|e| AppError::Misc(format!("Failed to write IPA file: {e}")))?;

    op.complete("export")?;

    Ok(())
}

#[tauri::command]
async fn install_app_operation(
    app: AppHandle,
    window: Window,
    sideloader_state: State<'_, SideloaderMutex>,
    device_state: State<'_, DeviceMutex>,
    wireless_device_state: State<'_, WirelessDeviceMutex>,
) -> Result<(), AppError> {
    let emitter = TauriOperationUpdateEmitter::new(&window);
    let op = Operation::new("sideload".to_string(), &emitter);
    op.start("sign")?;
    let ipa = app
        .dialog()
        .file()
        .add_filter("IPA Files", &["ipa"])
        .blocking_pick_file();
    let Some(ipa) = ipa else {
        return op.fail("sign", AppError::Misc("No file selected".into()));
    };

    install_app_internal(
        sideloader_state,
        &device_state,
        &wireless_device_state,
        &op,
        op.fail_if_err(
            "sign",
            ipa.into_path()
                .map_err(|e| AppError::Misc(format!("Failed to get selected path: {e}"))),
        )?,
    )
    .await?;
    Ok(())
}

async fn download_internal<'a>(
    op: &Operation<'a>,
    live_container: bool,
    nightly: bool,
) -> Result<PathBuf, AppError> {
    op.start("download")?;
    let download_url = get_download_url(live_container, nightly);
    let response = reqwest::get(&download_url)
        .await
        .map_err(|e| AppError::Misc(format!("Failed to download sidestore: {e}")))?;
    let total_size = response
        .content_length()
        .ok_or_else(|| AppError::Misc("Failed to get content length".into()))?;
    let mut downloaded: u64 = 0;
    let mut stream = response.bytes_stream();
    let mut bytes = Vec::with_capacity(total_size as usize);
    let mut last_progress_update: f32 = 0.0;
    while let Some(item) = stream.next().await {
        let chunk =
            item.map_err(|e| AppError::Misc(format!("Failed to download sidestore: {e}")))?;
        downloaded += chunk.len() as u64;
        bytes.extend_from_slice(&chunk);
        let progress = downloaded as f32 / total_size as f32;
        if progress - last_progress_update >= 0.01 {
            op.progress("download", progress)?;
            last_progress_update = progress;
        }
    }
    let temp_dir = isideload_vfs::fs::temp_dir();
    let temp_file_path = temp_dir.join("sidestore.ipa");
    isideload_vfs::fs::write(&temp_file_path, &bytes)
        .map_err(|e| AppError::Misc(format!("Failed to write sidestore to disk: {e}")))?;
    Ok(temp_file_path)
}

async fn install_app_internal<'a>(
    sideloader_state: State<'_, SideloaderMutex>,
    device_state: &State<'_, DeviceMutex>,
    wireless_device_state: &State<'_, WirelessDeviceMutex>,
    op: &Operation<'a>,
    path: PathBuf,
) -> Result<(), AppError> {
    let mut sideloader_lock = sideloader_state.lock().await;

    let (sideloader, _) = op.fail_if_err(
        "sign",
        sideloader_lock
            .as_mut()
            .ok_or_else(|| AppError::Misc("Not logged in".into())),
    )?;

    let device_lock = device_state.lock().await;

    let device = op.fail_if_err(
        "sign",
        device_lock
            .as_ref()
            .ok_or_else(|| AppError::Misc("No device provider available".into())),
    )?;

    if let Some((adapter, handshake)) = wireless_device_state.lock().await.as_mut() {
        sign_and_install_app_rsd(
            op,
            sideloader,
            &device.info,
            adapter,
            handshake,
            path,
            || async {},
        )
        .await?;
    } else {
        let device_provider = op.fail_if_err("sign", get_provider(&device.info).await)?;
        sign_and_install_app(
            op,
            sideloader,
            &device.info,
            &device_provider,
            path,
            || async {},
        )
        .await?;
    }

    Ok(())
}

#[tauri::command]
async fn get_certificates(
    sideloader_state: State<'_, SideloaderMutex>,
) -> Result<Vec<CertificateInfo>, AppError> {
    let mut sideloader_lock = sideloader_state.lock().await;

    let (sideloader, _) = sideloader_lock
        .as_mut()
        .ok_or_else(|| AppError::Misc("Not logged in".into()))?;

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
        .ok_or_else(|| AppError::Misc("Not logged in".into()))?;

    iloader_core::account::revoke_certificate(serial_number, sideloader).await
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
            install_sidestore_operation,
            install_app_operation,
            select_device,
            get_selected_device,
            get_certificates,
            revoke_certificate,
            installed_pairing_apps,
            cancel_pairing,
            export_sidestore_operation,
            place_pairing_cmd,
            delete_stored_pairing,
            logout,
            connect_new_wireless,
            list_wireless_devices,
            reconnect_wireless_device,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
