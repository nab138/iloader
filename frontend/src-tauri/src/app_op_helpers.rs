use std::path::PathBuf;

use futures::StreamExt;
use iloader_core::{
    error::AppError,
    operation::Operation,
    sideload::{sign_and_install_app, sign_and_install_app_rsd},
};
use isideload::sideload::application::SpecialApp;
use tauri::State;

use crate::{DeviceMutex, SideloaderMutex, WirelessDeviceMutex, device::get_provider};

pub async fn download_ipa<'a>(op: &Operation<'a>, download_url: &str) -> Result<PathBuf, AppError> {
    let response = reqwest::get(download_url)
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

pub async fn install_app_internal<'a>(
    sideloader_state: State<'_, SideloaderMutex>,
    device_state: &State<'_, DeviceMutex>,
    wireless_device_state: &State<'_, WirelessDeviceMutex>,
    op: &Operation<'a>,
    path: PathBuf,
) -> Result<Option<SpecialApp>, AppError> {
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

    Ok(
        if let Some((adapter, handshake)) = wireless_device_state.lock().await.as_mut() {
            sign_and_install_app_rsd(
                op,
                sideloader,
                &device,
                adapter,
                handshake,
                path,
                || async {},
            )
            .await?
        } else {
            let device_provider = op.fail_if_err("sign", get_provider(&device.info).await)?;
            sign_and_install_app(op, sideloader, &device, &device_provider, path, || async {})
                .await?
        },
    )
}
