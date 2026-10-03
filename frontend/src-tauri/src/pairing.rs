use idevice::{
    IdeviceService, house_arrest::HouseArrestClient, installation_proxy::InstallationProxyClient,
};
use iloader_core::{
    error::AppError,
    place_pairing::{PairingAppInfo, place_file},
};
use isideload::util::storage::SideloadingStorage;
use tauri::State;

use crate::{DeviceMutex, WirelessDeviceMutex, device::get_provider};

#[tauri::command]
pub async fn place_pairing_cmd(
    device_state: State<'_, DeviceMutex>,
    wireless_device_state: State<'_, WirelessDeviceMutex>,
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

    let house_arrest =
        if let Some((adapter, handshake)) = wireless_device_state.lock().await.as_mut() {
            handshake.connect::<HouseArrestClient>(adapter).await
        } else {
            let provider = get_provider(&device.info).await?;

            HouseArrestClient::connect(&provider).await
        }
        .map_err(|e| {
            AppError::DeviceComsWithMessage(
                "Failed to connect to house arrest".into(),
                e.to_string(),
            )
        })?;

    place_file(&device.pairing, house_arrest, bundle_id, path).await
}

#[tauri::command]
pub async fn installed_pairing_apps(
    device_state: State<'_, DeviceMutex>,
    wireless_device_state: State<'_, WirelessDeviceMutex>,
) -> Result<Vec<PairingAppInfo>, AppError> {
    let device = {
        let device_guard = device_state.lock().await;
        match &*device_guard {
            Some(d) => d.clone(),
            None => return Err(AppError::NoDeviceSelected),
        }
    };

    let mut proxy = if let Some((adapter, handshake)) = wireless_device_state.lock().await.as_mut()
    {
        handshake.connect::<InstallationProxyClient>(adapter).await
    } else {
        let provider = get_provider(&device.info).await?;

        InstallationProxyClient::connect(&provider).await
    }
    .map_err(|e| {
        AppError::DeviceComsWithMessage(
            "Failed to connect to installation proxy".into(),
            e.to_string(),
        )
    })?;

    iloader_core::place_pairing::installed_pairing_apps(&mut proxy).await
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
