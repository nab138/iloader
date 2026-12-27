use idevice::{
    IdeviceService,
    lockdown::LockdownClient,
    provider::UsbmuxdProvider,
    usbmuxd::{Connection, UsbmuxdAddr, UsbmuxdConnection, UsbmuxdDevice},
};
use iloader_core::error::AppError;
use iloader_core::{
    device::{ConnectionType, DeviceInfo, DeviceInfoWithPairing},
    pairing::pairing_file,
};
use tauri::State;
use tracing::{error, warn};

use crate::{CancelMutex, DeviceMutex, WirelessDeviceMutex};

pub async fn get_usbmuxd() -> Result<UsbmuxdConnection, AppError> {
    UsbmuxdConnection::default()
        .await
        .map_err(|e| AppError::Usbmuxd("Failed to connect to usbmuxd".into(), e.to_string()))
}

#[tauri::command]
pub async fn get_devices(
    device_state: State<'_, DeviceMutex>,
) -> Result<Vec<Result<DeviceInfo, AppError>>, AppError> {
    let mut usbmuxd = get_usbmuxd().await?;

    let mut devs = usbmuxd.get_devices().await.map_err(|e| {
        AppError::Usbmuxd("Failed to list devices from usbmuxd".into(), e.to_string())
    })?;
    if devs.is_empty() {
        return Ok(vec![]);
    }

    let mut unique_devs: Vec<UsbmuxdDevice> = Vec::with_capacity(devs.len());
    for device in devs.drain(..) {
        if let Some(existing) = unique_devs
            .iter_mut()
            .find(|existing| existing.udid == device.udid)
        {
            warn!("Multiple devices found with the same UDID, using USB connection");
            if matches!(device.connection_type, Connection::Usb) {
                *existing = device;
            }
        } else {
            unique_devs.push(device);
        }
    }
    devs = unique_devs;

    let usbmuxd_addr = UsbmuxdAddr::from_env_var().map_err(|e| {
        AppError::Usbmuxd(
            "Invalid usbmuxd address from environment".into(),
            e.to_string(),
        )
    })?;

    let device_info_futures: Vec<_> = devs
        .iter()
        .map(|d| {
            let usbmuxd_addr = usbmuxd_addr.clone();
            async move {
                let provider = d.to_provider(usbmuxd_addr, "iloader");
                let connection_type = match d.connection_type {
                    Connection::Usb => ConnectionType::USB,
                    Connection::Network(_) => ConnectionType::Network,
                    Connection::Unknown(_) => ConnectionType::Unknown,
                };

                let mut lockdown_client =
                    LockdownClient::connect(&provider).await.map_err(|e| {
                        error!("Unable to connect to lockdown for {}: {e:?}", d.udid);
                        AppError::DeviceComsWithMessage(
                            "Unable to connect to lockdown".into(),
                            e.to_string(),
                        )
                    })?;

                let device_name_value = lockdown_client
                    .get_value(Some("DeviceName"), None)
                    .await
                    .map_err(|e| {
                    error!("Failed to fetch DeviceName for {}: {e:?}", d.udid);
                    AppError::DeviceComsWithMessage(
                        "Failed to fetch DeviceName".into(),
                        e.to_string(),
                    )
                })?;

                let device_name = device_name_value.as_string().ok_or_else(|| {
                    error!("DeviceName for {} was not a string", d.udid);
                    AppError::DeviceComs("DeviceName was not a string".into())
                })?;

                let model_value = lockdown_client
                    .get_value(Some("ProductType"), None)
                    .await
                    .map_err(|e| {
                        error!("Failed to fetch ProductType for {}: {e:?}", d.udid);
                        AppError::DeviceComsWithMessage(
                            "Failed to fetch ProductType".into(),
                            e.to_string(),
                        )
                    })?;

                let model = model_value.as_string().ok_or_else(|| {
                    error!("Model for {} was not a string", d.udid);
                    AppError::DeviceComs("Model was not a string".into())
                })?;

                let version_value = lockdown_client
                    .get_value(Some("ProductVersion"), None)
                    .await
                    .map_err(|e| {
                        error!("Failed to fetch ProductVersion for {}: {e:?}", d.udid);
                        AppError::DeviceComsWithMessage(
                            "Failed to fetch ProductVersion".into(),
                            e.to_string(),
                        )
                    })?;

                let version = version_value.as_string().ok_or_else(|| {
                    error!("ProductVersion for {} was not a string", d.udid);
                    AppError::DeviceComs("Product version was not a string".into())
                })?;

                let build_value = lockdown_client
                    .get_value(Some("BuildVersion"), None)
                    .await
                    .map_err(|e| {
                        error!("Failed to fetch BuildVersion for {}: {e:?}", d.udid);
                        AppError::DeviceComsWithMessage(
                            "Failed to fetch BuildVersion".into(),
                            e.to_string(),
                        )
                    })?;

                let build = build_value.as_string().ok_or_else(|| {
                    error!("BuildVersion for {} was not a string", d.udid);
                    AppError::DeviceComs("Build version was not a string".into())
                })?;

                Ok::<DeviceInfo, AppError>(DeviceInfo {
                    name: device_name.to_string(),
                    udid: d.udid.clone(),
                    connection_type,
                    version: version.to_string(),
                    build: build.to_string(),
                    model: model.to_string(),
                })
            }
        })
        .collect();

    let device_infos = futures::future::join_all(device_info_futures).await;

    let mut selected_device = device_state.lock().await;
    if selected_device
        .as_ref()
        .is_some_and(|selected| !devs.iter().any(|d| d.udid == selected.info.udid))
    {
        *selected_device = None;
    }
    Ok(device_infos)
}

#[tauri::command]
pub async fn select_device(
    device_state: State<'_, DeviceMutex>,
    wireless_device_state: State<'_, WirelessDeviceMutex>,
    cancel_state: State<'_, CancelMutex>,
    device: Option<DeviceInfo>,
) -> Result<(), AppError> {
    if device.is_none() {
        let mut device_state = device_state.lock().await;
        *device_state = None;
        let mut guard = wireless_device_state.lock().await;
        *guard = None;
        return Ok(());
    }
    let device = device.unwrap();

    let mut usbmuxd = get_usbmuxd().await?;

    let token = tokio_util::sync::CancellationToken::new();
    {
        let mut guard = cancel_state.lock().await;
        if let Some(old) = guard.replace(token.clone()) {
            old.cancel();
        }
    }

    let store = isideload::util::storage::new_storage();

    let pairing = usbmuxd.get_pair_record(&device.udid).await.map_err(|e| {
        AppError::LockdownPairing(
            "Failed to get pairing record for device".into(),
            e.to_string(),
        )
    })?;

    let pairing_result = pairing_file(
        &store,
        pairing,
        &mut get_provider(&device).await?,
        &device.clone(),
        token.clone(),
    )
    .await;

    if !token.is_cancelled() {
        let mut guard = cancel_state.lock().await;
        *guard = None;
    }

    let mut guard = wireless_device_state.lock().await;
    *guard = None;

    let pairing = pairing_result?;

    let device_with_pairing = DeviceInfoWithPairing {
        info: device,
        pairing,
    };
    let mut device_state = device_state.lock().await;
    *device_state = Some(device_with_pairing);
    Ok(())
}

#[tauri::command]
pub async fn get_selected_device(
    device_state: State<'_, DeviceMutex>,
) -> Result<Option<DeviceInfo>, AppError> {
    let device_lock = device_state.lock().await;
    match device_lock.as_ref() {
        Some(device_info_with_pairing) => Ok(Some(device_info_with_pairing.info.clone())),
        None => Ok(None),
    }
}

pub async fn get_provider(device_info: &DeviceInfo) -> Result<UsbmuxdProvider, AppError> {
    get_provider_from_connection(device_info, &mut (get_usbmuxd().await?)).await
}

pub async fn get_provider_from_connection(
    device_info: &DeviceInfo,
    connection: &mut UsbmuxdConnection,
) -> Result<UsbmuxdProvider, AppError> {
    let device = connection
        .get_device(&device_info.udid)
        .await
        .map_err(|e| {
            AppError::DeviceComsWithMessage("Failed to get device".into(), e.to_string())
        })?;

    let provider = device.to_provider(
        UsbmuxdAddr::from_env_var().map_err(|e| {
            AppError::DeviceComsWithMessage("Failed to get usbmuxd address".into(), e.to_string())
        })?,
        "iloader",
    );
    Ok(provider)
}
