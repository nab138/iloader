use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::{
    account::{Account, AccountState},
    device::{
        DeviceInfoMutex, DeviceInfoWithPairing, get_provider, get_provider_from_connection,
        get_usbmuxd,
    },
    error::AppError,
    operation::Operation,
    pairing::{get_sidestore_info, place_file},
};
use isideload::{dev::devices::DevicesApi, sideload::install::install_app};
use rootcause::prelude::*;
use tauri::{AppHandle, Manager, State, Window};

async fn sideload(
    device: &DeviceInfoWithPairing,
    account: &mut Account,
    app_path: PathBuf,
) -> Result<(), AppError> {
    // Sideloader::install_app would pick the first team. Use the explicit-team API
    // for both device registration and signing, including the pairing file.
    let (sideloader, team) = account.signer()?;
    let provider = get_provider(&device.info).await?;
    sideloader
        .get_dev_session()
        .ensure_device_registered(team, &device.info.name, &device.info.udid, None)
        .await?;

    let (signed_app, _) = sideloader
        .sign_app(
            app_path.clone(),
            Some(team.clone()),
            None::<fn(f32) -> std::future::Ready<()>>,
            Some(&device.pairing),
            Some(&device.info.udid),
        )
        .await?;

    tracing::info!("Transferring App...");
    let last_progress = AtomicU64::new(0);
    let result = install_app(&provider, &signed_app, |progress| {
        if progress >= last_progress.load(Ordering::Relaxed) + 10 {
            last_progress.store(progress, Ordering::Relaxed);
            tracing::info!("Installing: {}%", progress);
        }
    })
    .await
    .context("Failed to install app on device");

    if signed_app != app_path
        && let Err(e) = tokio::fs::remove_dir_all(&signed_app).await
    {
        tracing::warn!("Failed to remove temporary signed app file: {}", e);
    }
    result.map_err(|err| AppError::from(err.into_dynamic()))
}

#[tauri::command]
pub async fn sideload_operation(
    window: Window,
    device_state: State<'_, DeviceInfoMutex>,
    state: State<'_, AccountState>,
    app_path: String,
) -> Result<(), AppError> {
    let op = Operation::new("sideload".to_string(), &window);
    op.start("install")?;
    let mut account = op.fail_if_err("install", state.active())?;
    let device = op.fail_if_err(
        "install",
        device_state
            .lock()
            .unwrap()
            .clone()
            .ok_or(AppError::NoDeviceSelected),
    )?;
    op.fail_if_err(
        "install",
        sideload(&device, &mut account, app_path.into()).await,
    )?;
    op.complete("install")?;
    Ok(())
}

#[tauri::command]
pub async fn install_sidestore_operation(
    handle: AppHandle,
    window: Window,
    device_state: State<'_, DeviceInfoMutex>,
    state: State<'_, AccountState>,
    nightly: bool,
    live_container: bool,
) -> Result<(), AppError> {
    let op = Operation::new("install_sidestore".to_string(), &window);
    op.start("download")?;
    let mut account = op.fail_if_err("download", state.active())?;
    let (_, team) = op.fail_if_err("download", account.signer())?;
    let team_id = team.team_id.clone();
    // TODO: Cache & check version to avoid re-downloading
    let (filename, url) = if live_container {
        if nightly {
            (
                "LiveContainerSideStore-Nightly.ipa",
                "https://github.com/LiveContainer/LiveContainer/releases/download/nightly/LiveContainer+SideStore.ipa",
            )
        } else {
            (
                "LiveContainerSideStore.ipa",
                "https://github.com/LiveContainer/LiveContainer/releases/latest/download/LiveContainer+SideStore.ipa",
            )
        }
    } else if nightly {
        (
            "SideStore-Nightly.ipa",
            "https://github.com/SideStore/SideStore/releases/download/nightly/SideStore.ipa",
        )
    } else {
        (
            "SideStore.ipa",
            "https://github.com/SideStore/SideStore/releases/latest/download/SideStore.ipa",
        )
    };

    let dest = handle
        .path()
        .temp_dir()
        .map_err(|e| AppError::Filesystem("Failed to get temp dir".into(), e.to_string()))?
        .join(filename);
    op.fail_if_err("download", download(url, &dest).await)?;
    op.move_on("download", "install")?;
    let device = {
        let device_guard = device_state.lock().unwrap();
        match &*device_guard {
            Some(d) => d.clone(),
            None => return op.fail("install", AppError::NoDeviceSelected),
        }
    };
    op.fail_if_err("install", sideload(&device, &mut account, dest).await)?;
    op.move_on("install", "pairing")?;
    let sidestore_info = op.fail_if_err(
        "pairing",
        get_sidestore_info(&device.info, live_container, &team_id).await,
    )?;
    if let Some(info) = sidestore_info {
        let mut usbmuxd = op.fail_if_err("pairing", get_usbmuxd().await)?;

        let provider = op.fail_if_err(
            "pairing",
            get_provider_from_connection(&device.info, &mut usbmuxd).await,
        )?;

        op.fail_if_err(
            "pairing",
            place_file(device.pairing, &provider, info.bundle_id, info.path).await,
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

pub async fn download(url: impl AsRef<str>, dest: &PathBuf) -> Result<(), AppError> {
    let response = reqwest::get(url.as_ref())
        .await
        .map_err(|e| AppError::Download(e.to_string()))?;
    if !response.status().is_success() {
        return Err(AppError::Download(format!(
            "Failed to download file: HTTP {}",
            response.status()
        )));
    }

    let bytes = response
        .bytes()
        .await
        .map_err(|e| AppError::Download(e.to_string()))?;
    tokio::fs::write(dest, &bytes).await.map_err(|e| {
        AppError::Filesystem("Failed to write downloaded file".into(), e.to_string())
    })?;

    Ok(())
}
