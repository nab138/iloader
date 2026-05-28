use std::{sync::Mutex, time::Duration};

use idevice::provider::UsbmuxdProvider;
use iloader_core::{account::Account, error::AppError, operation::Operation};
use isideload::{
    auth::builder::AppleAccountBuilder,
    dev::developer_session::DeveloperSession,
    sideload::{SideloaderBuilder, sideloader::Sideloader},
};
use tauri::{Emitter, Listener, Manager, State, Window};

pub mod device;
pub mod logging;
pub mod operation;
pub type ProviderMutex = Mutex<Option<UsbmuxdProvider>>;
pub type SideloaderMutex = Mutex<Option<(Sideloader, Account)>>;

use device::get_devices;
use operation::TauriOperationUpdateEmitter;
use tracing_subscriber::{Layer, Registry, fmt, layer::SubscriberExt, util::SubscriberInitExt};

#[tauri::command]
async fn login(
    window: tauri::Window,
    sideloader_state: State<'_, SideloaderMutex>,
    email: String,
    password: String,
) -> Result<(), AppError> {
    let tfa_closure = {
        let window = window.clone();
        move || {
            let window = window.clone();
            async move {
                window
                    .emit("2fa-required", ())
                    .expect("Failed to emit 2fa-required event");

                let (tx, rx) = std::sync::mpsc::channel::<String>();
                let handler_id = window.listen("2fa-recieved", move |event| {
                    let code = event.payload();
                    let _ = tx.send(code.to_string());
                });

                let result = rx.recv_timeout(Duration::from_secs(120));
                window.unlisten(handler_id);

                match result {
                    Ok(code) => Some(code.trim_matches('"').to_string()),
                    Err(_) => None,
                }
            }
        }
    };

    let mut account = AppleAccountBuilder::new(&email)
        .login(&password, tfa_closure)
        .await?;

    let dev_session = DeveloperSession::from_account(&mut account).await?;

    let sideloader = SideloaderBuilder::new(dev_session, email.to_lowercase())
        .machine_name("iloader".into())
        // .max_certs_behavior(MaxCertsBehavior::Prompt(Box::new(max_certs_callback)))
        .build();

    *sideloader_state
        .lock()
        .map_err(|_| AppError::Misc("Failed to acquire sideloader lock".to_string()))? =
        Some((sideloader, Account::from_account(&account)?));

    Ok(())
}

#[tauri::command]
async fn logged_in_as(
    sideloader_state: State<'_, SideloaderMutex>,
) -> Result<Option<Account>, AppError> {
    let sideloader_lock = sideloader_state
        .lock()
        .map_err(|_| AppError::Misc("Failed to acquire sideloader lock".to_string()))?;
    Ok(sideloader_lock.as_ref().map(|(_, account)| account.clone()))
}

#[tauri::command]
async fn install_sidestore_operation(
    window: Window,
    sideloader_state: State<'_, SideloaderMutex>,
    device_state: State<'_, ProviderMutex>,
    nightly: bool,
    livecontainer: bool,
) -> Result<(), AppError> {
    let emitter = TauriOperationUpdateEmitter::new(&window);
    let op = Operation::new("install_sidestore".to_string(), &emitter);
    op.start("download")?;

    Ok(())
}

#[tauri::command]
async fn install_app_operation(
    window: Window,
    sideloader_state: State<'_, SideloaderMutex>,
    device_state: State<'_, ProviderMutex>,
) -> Result<(), AppError> {
    let emitter = TauriOperationUpdateEmitter::new(&window);
    let op = Operation::new("sideload".to_string(), &emitter);
    op.start("sign")?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            app.manage(ProviderMutex::new(None));
            app.manage(SideloaderMutex::new(None));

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
            install_app_operation
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
