use idevice::{IdeviceService, lockdown::LockdownClient, provider::IdeviceProvider};
use iloader_core::{
    device::{ConnectionType, DeviceInfo, DeviceInfoWithPairing},
    error::{AppError, WasmError},
    pairing::pairing_file,
};
use std::sync::Mutex;
use wasm_bindgen::prelude::*;
use web_sys::console;

use crate::{CANCEL_TOKEN, IDEVICE, local_storage::LocalStorage, webusb::get_webusb_provider};

pub static LABEL: &str = "iloader-web";

#[wasm_bindgen]
pub async fn get_devices() -> Result<JsValue, WasmError> {
    let provider_res = get_webusb_provider(LABEL).await;

    if let Err(e) = &provider_res {
        if let AppError::WebUSB(msg) = e {
            if msg.contains("No device selected") {
                return Ok(serde_wasm_bindgen::to_value(&Vec::<DeviceInfo>::new())
                    .map_err(|e| AppError::Misc(format!("serde to JsValue: {e:?}")))?);
            }
        }
    }
    let mut provider = provider_res?;

    let mut lockdown_client = LockdownClient::connect(&provider).await.map_err(|e| {
        console::error_1(&format!("Unable to connect to lockdown: {e:?}").into());
        AppError::DeviceComsWithMessage("Unable to connect to lockdown".into(), e.to_string())
    })?;

    let device_name_value = lockdown_client
        .get_value(Some("DeviceName"), None)
        .await
        .map_err(|e| {
            console::error_1(&format!("Failed to fetch DeviceName: {e:?}").into());
            AppError::DeviceComsWithMessage("Failed to fetch DeviceName".into(), e.to_string())
        })?;

    let device_name = device_name_value.as_string().ok_or_else(|| {
        console::error_1(&format!("DeviceName was not a string").into());
        AppError::DeviceComs("DeviceName was not a string".into())
    })?;

    let event = web_sys::CustomEvent::new("pairing").map_err(|e| {
        AppError::Misc(serde_wasm_bindgen::from_value(e).unwrap_or("Unknown error".to_string()))
    })?;
    let js_name = serde_wasm_bindgen::to_value(&device_name)
        .map_err(|e| AppError::Misc(format!("serde to JsValue: {e:?}")))?;
    event.init_custom_event_with_can_bubble_and_cancelable_and_detail(
        &format!("pairing"),
        true,
        false,
        &js_name,
    );

    if let Some(window) = web_sys::window() {
        window.dispatch_event(&event).map_err(|e| {
            AppError::OperationUpdate(
                serde_wasm_bindgen::from_value(e).unwrap_or("Unknown error".to_string()),
            )
        })?;
    }

    let model_value = lockdown_client
        .get_value(Some("ProductType"), None)
        .await
        .map_err(|e| {
            console::error_1(&format!("Failed to fetch ProductType: {e:?}").into());
            AppError::DeviceComsWithMessage("Failed to fetch ProductType".into(), e.to_string())
        })?;

    let model = model_value.as_string().ok_or_else(|| {
        console::error_1(&format!("ProductType was not a string").into());
        AppError::DeviceComs("ProductType was not a string".into())
    })?;

    let version_value = lockdown_client
        .get_value(Some("ProductVersion"), None)
        .await
        .map_err(|e| {
            console::error_1(&format!("Failed to fetch ProductVersion: {e:?}").into());
            AppError::DeviceComsWithMessage("Failed to fetch ProductVersion".into(), e.to_string())
        })?;

    let version = version_value.as_string().ok_or_else(|| {
        console::error_1(&format!("ProductVersion was not a string").into());
        AppError::DeviceComs("Product version was not a string".into())
    })?;

    let build_value = lockdown_client
        .get_value(Some("BuildVersion"), None)
        .await
        .map_err(|e| {
            console::error_1(&format!("Failed to fetch BuildVersion: {e:?}").into());
            AppError::DeviceComsWithMessage("Failed to fetch BuildVersion".into(), e.to_string())
        })?;

    let build = build_value.as_string().ok_or_else(|| {
        console::error_1(&format!("BuildVersion was not a string").into());
        AppError::DeviceComs("Build version was not a string".into())
    })?;

    let udid_value = lockdown_client
        .get_value(Some("UniqueDeviceID"), None)
        .await
        .map_err(|e| {
            console::error_1(&format!("Failed to fetch UniqueDeviceID: {e:?}").into());
            AppError::DeviceComsWithMessage("Failed to fetch UniqueDeviceID".into(), e.to_string())
        })?;

    let udid = udid_value.as_string().ok_or_else(|| {
        console::error_1(&format!("UniqueDeviceID was not a string").into());
        AppError::DeviceComs("UniqueDeviceID was not a string".into())
    })?;

    let devices: Vec<DeviceInfo> = vec![DeviceInfo {
        name: device_name.to_string(),
        udid: udid.to_string(),
        connection_type: ConnectionType::WebUSB,
        version: version.to_string(),
        build: build.to_string(),
        model: model.to_string(),
    }];

    let device = devices[0].clone();

    let token = tokio_util::sync::CancellationToken::new();
    {
        let mut guard = CANCEL_TOKEN
            .get_or_init(|| Mutex::new(None))
            .lock()
            .map_err(|e| AppError::Misc(format!("Failed to acquire cancel token mutex: {e:?}")))?;
        if let Some(old) = guard.replace(token.clone()) {
            old.cancel();
        }
    }

    let pairing = provider.get_pairing_file().await.map_err(|e| {
        console::error_1(&format!("Failed to get pairing file: {e:?}").into());
        AppError::LockdownPairing("Failed to get pairing file".into(), e.to_string())
    })?;

    let pairing_result = pairing_file(
        &LocalStorage::new()?,
        pairing,
        &mut provider,
        &device.clone(),
        token.clone(),
    )
    .await;

    if !token.is_cancelled() {
        let mut guard = CANCEL_TOKEN
            .get_or_init(|| Mutex::new(None))
            .lock()
            .map_err(|e| AppError::Misc(format!("Failed to acquire cancel token mutex: {e:?}")))?;
        *guard = None;
    }

    let pairing = pairing_result?;

    let device_with_pairing = DeviceInfoWithPairing {
        info: device,
        pairing,
    };

    let mutex = IDEVICE.get_or_init(|| Mutex::new(None));
    *mutex
        .lock()
        .map_err(|e| AppError::Misc(format!("Failed to acquire mutex: {e:?}")))? =
        Some((provider, device_with_pairing));

    Ok(serde_wasm_bindgen::to_value(&devices)
        .map_err(|e| AppError::Misc(format!("serde to JsValue: {e:?}")))?)
}

#[wasm_bindgen]
pub fn get_selected_device() -> Result<JsValue, WasmError> {
    let mutex = IDEVICE.get_or_init(|| Mutex::new(None));
    let device_guard = mutex
        .lock()
        .map_err(|e| AppError::Misc(format!("Failed to acquire mutex: {e:?}")))?;

    let device_info = device_guard.as_ref().map(|(_, info)| info.info.clone());

    Ok(serde_wasm_bindgen::to_value(&device_info)
        .map_err(|e| AppError::Misc(format!("serde to JsValue: {e:?}")))?)
}
