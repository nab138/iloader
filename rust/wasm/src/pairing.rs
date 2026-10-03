use idevice::{
    IdeviceService, house_arrest::HouseArrestClient, installation_proxy::InstallationProxyClient,
};
use iloader_core::error::{AppError, WasmError};
use isideload::util::storage::SideloadingStorage;
use std::sync::Mutex;
use wasm_bindgen::prelude::*;

use crate::{CANCEL_TOKEN, IDEVICE, local_storage::LocalStorage};

#[wasm_bindgen]
pub fn cancel_pairing() -> Result<(), WasmError> {
    let mut guard = CANCEL_TOKEN
        .get_or_init(|| Mutex::new(None))
        .lock()
        .map_err(|e| AppError::Misc(format!("Failed to acquire cancel token mutex: {e:?}")))?;
    if let Some(token) = guard.take() {
        token.cancel();
    }
    Ok(())
}

#[wasm_bindgen]
pub fn delete_stored_pairing() -> Result<(), WasmError> {
    let mutex = IDEVICE.get_or_init(|| Mutex::new(None));
    let device_guard = mutex
        .lock()
        .map_err(|e| AppError::Misc(format!("Failed to acquire mutex: {e:?}")))?;

    let device_info = device_guard.as_ref().map(|(_, info)| info.clone());

    if device_info.is_none() {
        Err(AppError::NoDeviceSelected)?;
    }

    let device_info = device_info.unwrap();

    let storage = LocalStorage::new()?;

    storage.delete(&format!("rppairing_file_{}", device_info.info.udid))?;
    Ok(())
}

#[wasm_bindgen]
pub async fn installed_pairing_apps() -> Result<JsValue, WasmError> {
    let mutex = IDEVICE.get_or_init(|| Mutex::new(None));
    let device_guard = mutex
        .lock()
        .map_err(|e| AppError::Misc(format!("Failed to acquire mutex: {e:?}")))?;

    let (provider, _) = device_guard
        .as_ref()
        .ok_or_else(|| AppError::NoDeviceSelected)?;

    let mut installation_proxy = InstallationProxyClient::connect(provider)
        .await
        .map_err(|e| {
            AppError::DeviceComsWithMessage(
                "Failed to connect to installation proxy".into(),
                e.to_string(),
            )
        })?;

    let apps = iloader_core::place_pairing::installed_pairing_apps(&mut installation_proxy).await?;

    Ok(serde_wasm_bindgen::to_value(&apps)
        .map_err(|e| AppError::Misc(format!("serde to JsValue: {e:?}")))?)
}

#[wasm_bindgen]
pub async fn place_pairing_file(bundle_id: String, path: String) -> Result<(), WasmError> {
    let mutex = IDEVICE.get_or_init(|| Mutex::new(None));
    let device_guard = mutex
        .lock()
        .map_err(|e| AppError::Misc(format!("Failed to acquire mutex: {e:?}")))?;

    let (provider, device_info) = device_guard
        .as_ref()
        .ok_or_else(|| AppError::NoDeviceSelected)?;

    let house_arrest = HouseArrestClient::connect(provider).await.map_err(|e| {
        AppError::DeviceComsWithMessage(
            "Failed to connect to house arrest client".into(),
            e.to_string(),
        )
    })?;

    iloader_core::place_pairing::place_file(&device_info.pairing, house_arrest, bundle_id, path)
        .await?;

    Ok(())
}
