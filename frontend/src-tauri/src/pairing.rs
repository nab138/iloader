use iloader_core::{
    error::AppError,
    place_pairing::{PairingAppInfo, place_file},
};
use isideload::util::storage::SideloadingStorage;
use tauri::State;

use crate::{DeviceMutex, device::get_provider};

#[tauri::command]
pub async fn place_pairing_cmd(
    device_state: State<'_, DeviceMutex>,
    bundle_id: String,
    path: String,
) -> Result<(), AppError> {
    let device = {
        let device_guard = device_state.lock().await;
        match &*device_guard {
            Some(d) => d.clone(),
            None => return Err(AppError::NoDeviceSelected),
        }
    };

    let provider = get_provider(&device.info).await?;

    place_file(&device.pairing, &provider, bundle_id, path).await
}

#[tauri::command]
pub async fn installed_pairing_apps(
    device_state: State<'_, DeviceMutex>,
) -> Result<Vec<PairingAppInfo>, AppError> {
    let device = {
        let device_guard = device_state.lock().await;
        match &*device_guard {
            Some(d) => d.clone(),
            None => return Err(AppError::NoDeviceSelected),
        }
    };

    let provider = get_provider(&device.info).await?;

    iloader_core::place_pairing::installed_pairing_apps(&provider).await
}

#[tauri::command]
pub async fn delete_stored_pairing(device_state: State<'_, DeviceMutex>) -> Result<(), AppError> {
    let device = {
        let device_guard = device_state.lock().await;
        match &*device_guard {
            Some(d) => d.clone(),
            None => return Err(AppError::NoDeviceSelected),
        }
    };

    let store = isideload::util::storage::new_storage();

    store.delete(&format!("rppairing_file_{}", device.info.udid))?;
    Ok(())
}
