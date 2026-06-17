use idevice::{
    IdeviceService,
    lockdown::LockdownClient,
    provider::UsbmuxdProvider,
    usbmuxd::{Connection, UsbmuxdAddr, UsbmuxdConnection},
};
use iloader_core::device::{ConnectionType, DeviceInfo, DeviceInfoWithPairing};
use iloader_core::error::AppError;
use tauri::State;

use crate::DeviceMutex;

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

    let devs = usbmuxd.get_devices().await.map_err(|e| {
        AppError::Usbmuxd("Failed to list devices from usbmuxd".into(), e.to_string())
    })?;
    if devs.is_empty() {
        return Ok(vec![]);
    }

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
                        eprintln!("Unable to connect to lockdown for {}: {e:?}", d.udid);
                        AppError::DeviceComsWithMessage(
                            "Unable to connect to lockdown".into(),
                            e.to_string(),
                        )
                    })?;

                let device_name_value = lockdown_client
                    .get_value(Some("DeviceName"), None)
                    .await
                    .map_err(|e| {
                    eprintln!("Failed to fetch DeviceName for {}: {e:?}", d.udid);
                    AppError::DeviceComsWithMessage(
                        "Failed to fetch DeviceName".into(),
                        e.to_string(),
                    )
                })?;

                let device_name = device_name_value.as_string().ok_or_else(|| {
                    eprintln!("DeviceName for {} was not a string", d.udid);
                    AppError::DeviceComs("DeviceName was not a string".into())
                })?;

                let version_value = lockdown_client
                    .get_value(Some("ProductVersion"), None)
                    .await
                    .map_err(|e| {
                        eprintln!("Failed to fetch ProductVersion for {}: {e:?}", d.udid);
                        AppError::DeviceComsWithMessage(
                            "Failed to fetch ProductVersion".into(),
                            e.to_string(),
                        )
                    })?;

                let version = version_value.as_string().ok_or_else(|| {
                    eprintln!("ProductVersion for {} was not a string", d.udid);
                    AppError::DeviceComs("Product version was not a string".into())
                })?;

                Ok::<DeviceInfo, AppError>(DeviceInfo {
                    name: device_name.to_string(),
                    udid: d.udid.clone(),
                    connection_type,
                    version: version.to_string(),
                })
            }
        })
        .collect();

    let device_infos = futures::future::join_all(device_info_futures).await;

    if let Some(selected_device_info) = &*device_state.lock().await {
        if !devs
            .iter()
            .any(|d| d.udid == selected_device_info.info.udid)
        {
            *device_state.lock().await = None;
        }
    }
    Ok(device_infos)
}

#[tauri::command]
pub async fn select_device(
    device_state: State<'_, DeviceMutex>,
    device_info: DeviceInfo,
) -> Result<(), AppError> {
    let mut device_lock = device_state.lock().await;
    *device_lock = Some(device_info);
    Ok(())
}

#[tauri::command]
pub async fn get_selected_device(
    device_state: State<'_, DeviceMutex>,
) -> Result<Option<DeviceInfoWithPairing>, AppError> {
    let device_lock = device_state.lock().await;
    Ok(device_lock.as_ref().cloned())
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
            AppError::DeviceComsWithMessage("Failed to get USBMUXD address".into(), e.to_string())
        })?,
        "iloader",
    );
    Ok(provider)
}
