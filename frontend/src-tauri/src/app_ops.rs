use idevice::{
    IdeviceService, house_arrest::HouseArrestClient, installation_proxy::InstallationProxyClient,
};
use iloader_core::{
    altsource::get_altsource_download_url,
    error::AppError,
    operation::Operation,
    place_pairing::{get_sidestore_info, place_file},
    sideload::sign_app,
};
use isideload::sideload::application::SpecialApp;
use tauri::{AppHandle, State, Window};
use tauri_plugin_dialog::DialogExt;

use crate::device::get_provider;
use crate::operation::TauriOperationUpdateEmitter;
use crate::{
    DeviceMutex, SideloaderMutex, WirelessDeviceMutex,
    app_op_helpers::{download_ipa, install_app_internal},
};

#[tauri::command]
pub async fn sideload_operation(
    window: Window,
    sideloader_state: State<'_, SideloaderMutex>,
    device_state: State<'_, DeviceMutex>,
    wireless_device_state: State<'_, WirelessDeviceMutex>,
    download_url: String,
    altsource: bool,
) -> Result<(), AppError> {
    let emitter = TauriOperationUpdateEmitter::new(&window);
    let op = Operation::new("sideload".to_string(), &emitter);
    op.start("download")?;
    let download = if altsource {
        op.fail_if_err(
            "download",
            get_altsource_download_url(&download_url)
                .await
                .map_err(AppError::from),
        )?
    } else {
        download_url
    };
    let temp_file_path = download_ipa(&op, &download).await?;
    op.move_on("download", "sign")?;
    let special = install_app_internal(
        sideloader_state,
        &device_state,
        &wireless_device_state,
        &op,
        temp_file_path,
    )
    .await?;
    if let Some(special) = special
        && (special == SpecialApp::SideStore || special == SpecialApp::SideStoreLc)
    {
        op.start("pairing")?;

        let device_lock = device_state.lock().await;

        let device = op.fail_if_err(
            "pairing",
            device_lock
                .as_ref()
                .ok_or_else(|| AppError::Misc("No device provider available".into())),
        )?;

        let mut proxy = op.fail_if_err(
            "pairing",
            if let Some((adapter, handshake)) = wireless_device_state.lock().await.as_mut() {
                handshake.connect::<InstallationProxyClient>(adapter).await
            } else {
                let provider = op.fail_if_err("pairing", get_provider(&device.info).await)?;

                InstallationProxyClient::connect(&provider).await
            }
            .map_err(|e| {
                AppError::DeviceComsWithMessage(
                    "Failed to connect to installation proxy".into(),
                    e.to_string(),
                )
            }),
        )?;

        let sidestore_info = op.fail_if_err(
            "pairing",
            get_sidestore_info(&mut proxy, special == SpecialApp::SideStoreLc).await,
        )?;

        if let Some(info) = sidestore_info {
            let house_arrest = op.fail_if_err(
                "pairing",
                if let Some((adapter, handshake)) = wireless_device_state.lock().await.as_mut() {
                    handshake.connect::<HouseArrestClient>(adapter).await
                } else {
                    let provider = op.fail_if_err("pairing", get_provider(&device.info).await)?;

                    HouseArrestClient::connect(&provider).await
                }
                .map_err(|e| {
                    AppError::DeviceComsWithMessage(
                        "Failed to connect to house arrest".into(),
                        e.to_string(),
                    )
                }),
            )?;
            op.fail_if_err(
                "pairing",
                place_file(&device.pairing, house_arrest, info.bundle_id, info.path).await,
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
    }

    Ok(())
}

#[tauri::command]
pub async fn export_operation(
    window: Window,
    sideloader_state: State<'_, SideloaderMutex>,
    app: AppHandle,
    download_url: String,
    altsource: bool,
) -> Result<(), AppError> {
    let emitter = TauriOperationUpdateEmitter::new(&window);
    let op = Operation::new("export".to_string(), &emitter);
    op.start("download")?;
    let download = if altsource {
        op.fail_if_err(
            "download",
            get_altsource_download_url(&download_url)
                .await
                .map_err(AppError::from),
        )?
    } else {
        download_url
    };
    let temp_file_path = download_ipa(&op, &download).await?;
    op.move_on("download", "sign")?;
    let mut sideloader_lock = sideloader_state.lock().await;

    let (sideloader, _) = op.fail_if_err(
        "sign",
        sideloader_lock
            .as_mut()
            .ok_or_else(|| AppError::Misc("Not logged in".into())),
    )?;

    let app_path = sign_app(&op, sideloader, temp_file_path, || async {}).await?;

    op.move_on("sign", "export")?;

    let payload_path = op.fail_if_err(
        "export",
        app_path
            .parent()
            .ok_or_else(|| AppError::Misc("Failed to get Payload directory".into())),
    )?;

    let payload_parent = op.fail_if_err(
        "export",
        payload_path
            .parent()
            .ok_or_else(|| AppError::Misc("Failed to get Payload parent directory".into())),
    )?;

    let bytes = op.fail_if_err(
        "export",
        crate::zip::zip_dir(&payload_parent).map_err(|e| AppError::from(e)),
    )?;

    let path = op.fail_if_err(
        "export",
        app.dialog()
            .file()
            .add_filter("iOS App Store Package (.ipa)", &["ipa"])
            .blocking_save_file()
            .ok_or(AppError::Misc("No file selected".into())),
    )?;

    op.fail_if_err(
        "export",
        std::fs::write(
            path.as_path()
                .ok_or(AppError::Misc("Invalid file selected".into()))?,
            bytes,
        )
        .map_err(|e| AppError::Misc(format!("Failed to write IPA file: {e}"))),
    )?;

    op.complete("export")?;

    Ok(())
}

#[tauri::command]
pub async fn import_operation(
    app: AppHandle,
    window: Window,
    sideloader_state: State<'_, SideloaderMutex>,
    device_state: State<'_, DeviceMutex>,
    wireless_device_state: State<'_, WirelessDeviceMutex>,
) -> Result<(), AppError> {
    let emitter = TauriOperationUpdateEmitter::new(&window);
    let op = Operation::new("import".to_string(), &emitter);
    op.start("sign")?;
    let ipa = app
        .dialog()
        .file()
        .add_filter("IPA Files", &["ipa"])
        .blocking_pick_file();
    let Some(ipa) = ipa else {
        return op.fail("sign", AppError::Misc("No file selected".into()));
    };

    install_app_internal(
        sideloader_state,
        &device_state,
        &wireless_device_state,
        &op,
        op.fail_if_err(
            "sign",
            ipa.into_path()
                .map_err(|e| AppError::Misc(format!("Failed to get selected path: {e}"))),
        )?,
    )
    .await?;
    Ok(())
}
