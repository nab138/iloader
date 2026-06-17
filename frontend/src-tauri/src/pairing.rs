use iloader_core::{error::AppError, place_pairing::place_file};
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
