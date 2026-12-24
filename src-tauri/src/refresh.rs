use idevice::{IdeviceService, misagent::MisagentClient};
use isideload::dev::app_ids::AppIdsApi;
use tauri::{State, Window};

use crate::{
    device::{DeviceInfoMutex, get_provider},
    error::AppError,
    operation::Operation,
    sideload::{SideloaderGuard, SideloaderMutex},
};

async fn refresh_app_id(
    device_state: State<'_, DeviceInfoMutex>,
    sideloader_state: State<'_, SideloaderMutex>,
    app_id_id: String,
) -> Result<(), AppError> {
    let device = {
        let device_lock = device_state.lock().unwrap();
        match &*device_lock {
            Some(d) => d.clone(),
            None => return Err(AppError::NoDeviceSelected),
        }
    };
    let provider = get_provider(&device.info).await?;

    let mut sideloader = SideloaderGuard::take(&sideloader_state)?;
    let team = sideloader.get_mut().get_team().await?;
    let dev_session = sideloader.get_mut().get_dev_session();
    let app_ids = dev_session.list_app_ids(&team, None).await?;
    let Some(selected_identifier) = app_ids
        .app_ids
        .iter()
        .find(|app_id| app_id.app_id_id == app_id_id)
        .map(|app_id| app_id.identifier.clone())
    else {
        return Err(AppError::Misc(format!(
            "App ID {} was not found",
            app_id_id
        )));
    };

    let extension_prefix = format!("{}.", selected_identifier);
    let mut matching_app_ids = app_ids
        .app_ids
        .into_iter()
        .filter(|app_id| {
            app_id.identifier == selected_identifier
                || app_id.identifier.starts_with(&extension_prefix)
        })
        .collect::<Vec<_>>();
    matching_app_ids.sort_by_key(|app_id| app_id.identifier.len());

    let mut profiles = Vec::new();
    for app_id in &matching_app_ids {
        profiles.push(
            dev_session
                .download_team_provisioning_profile(&team, app_id, None)
                .await?,
        );
    }
    drop(sideloader);

    let mut misagent = MisagentClient::connect(&provider).await.map_err(|e| {
        AppError::DeviceComsWithMessage("Failed to connect to misagent".into(), e.to_string())
    })?;
    for profile in profiles {
        misagent
            .install(profile.encoded_profile.as_ref().to_vec())
            .await
            .map_err(|e| {
                AppError::DeviceComsWithMessage(
                    "Failed to install provisioning profile".into(),
                    e.to_string(),
                )
            })?;
    }

    Ok(())
}

#[tauri::command]
pub async fn refresh_app_operation(
    window: Window,
    device_state: State<'_, DeviceInfoMutex>,
    sideloader_state: State<'_, SideloaderMutex>,
    app_id_id: String,
) -> Result<(), AppError> {
    let op = Operation::new("refresh_app".to_string(), &window);
    op.start("refresh")?;
    op.fail_if_err(
        "refresh",
        refresh_app_id(device_state, sideloader_state, app_id_id).await,
    )?;
    op.complete("refresh")?;
    Ok(())
}
