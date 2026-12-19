use std::path::PathBuf;

use idevice::{provider::IdeviceProvider, rsd::RsdHandshake, tcp::handle::AdapterHandle};
use isideload::{
    dev::devices::DevicesApi,
    sideload::{application::SpecialApp, sideloader::Sideloader},
    util::callbacks::{ExtensionsBehaviorCallback, MaxCertsCallback},
};
use tracing::info;

use crate::{device::DeviceInfoWithPairing, error::AppError, operation::Operation};
pub async fn sign_and_install_app<F, Fut>(
    op: &Operation<'_>,
    sideloader: &mut Sideloader<impl MaxCertsCallback, impl ExtensionsBehaviorCallback>,
    device_info: &DeviceInfoWithPairing,
    device_provider: &impl IdeviceProvider,
    path: PathBuf,
    yield_callback: F,
) -> Result<Option<SpecialApp>, AppError>
where
    F: Fn() -> Fut,
    Fut: Future<Output = ()>,
{
    let (signed_app_path, special) =
        sign_internal(op, sideloader, device_info, path, yield_callback).await?;

    op.fail_if_err(
        "install",
        isideload::sideload::install::install_app(device_provider, &signed_app_path, |progress| {
            let _ = op.progress("install", progress as f32 / 100.0);
        })
        .await
        .map_err(AppError::from),
    )?;

    // let _ = isideload_vfs::fs::remove_dir_all(signed_app_path);

    op.complete("install")?;

    Ok(special)
}

pub async fn sign_and_install_app_rsd<F, Fut>(
    op: &Operation<'_>,
    sideloader: &mut Sideloader<impl MaxCertsCallback, impl ExtensionsBehaviorCallback>,
    device_info: &DeviceInfoWithPairing,
    handle: &mut AdapterHandle,
    handshake: &mut RsdHandshake,
    path: PathBuf,
    yield_callback: F,
) -> Result<Option<SpecialApp>, AppError>
where
    F: Fn() -> Fut,
    Fut: Future<Output = ()>,
{
    let (signed_app_path, special) =
        sign_internal(op, sideloader, device_info, path, yield_callback).await?;

    op.fail_if_err(
        "install",
        isideload::sideload::install::install_app_rsd(
            handle,
            handshake,
            &signed_app_path,
            |progress| {
                let _ = op.progress("install", progress as f32 / 100.0);
            },
        )
        .await
        .map_err(AppError::from),
    )?;

    let _ = isideload_vfs::fs::remove_dir_all(signed_app_path);

    op.complete("install")?;

    Ok(special)
}

async fn sign_internal<F, Fut>(
    op: &Operation<'_>,
    sideloader: &mut Sideloader<impl MaxCertsCallback, impl ExtensionsBehaviorCallback>,
    device_info: &DeviceInfoWithPairing,
    path: PathBuf,
    yield_callback: F,
) -> Result<(PathBuf, Option<SpecialApp>), AppError>
where
    F: Fn() -> Fut,
    Fut: Future<Output = ()>,
{
    let _ = op.progress("sign", 0.15);

    let team = sideloader.get_team().await?;

    op.fail_if_err(
        "sign",
        sideloader
            .get_dev_session()
            .ensure_device_registered(&team, &device_info.info.name, &device_info.info.udid, None)
            .await
            .map_err(AppError::from),
    )?;

    let _ = op.progress("sign", 0.2);

    let out = op.fail_if_err(
        "sign",
        sideloader
            .sign_app(
                path,
                Some(team.clone()),
                true,
                Some(async |progress| {
                    let _ = op.progress("sign", 0.2 + (progress * 0.8));
                    // without this, the browser will just hang until signing is done, this lets progress updates be seen
                    yield_callback().await;
                }),
                Some(&device_info.pairing),
                Some(&device_info.info.udid),
            )
            .await
            .map_err(AppError::from),
    )?;

    op.move_on("sign", "install")?;

    info!("Transferring App...");

    Ok(out)
}

pub async fn sign_app<F, Fut, C, E>(
    op: &Operation<'_>,
    sideloader: &mut Sideloader<C, E>,
    path: PathBuf,
    yield_callback: F,
) -> Result<PathBuf, AppError>
where
    F: Fn() -> Fut,
    Fut: Future<Output = ()>,
    C: MaxCertsCallback,
    E: ExtensionsBehaviorCallback,
{
    let _ = op.progress("sign", 0.15);

    let team = sideloader.get_team().await?;

    let _ = op.progress("sign", 0.2);

    let (signed_app_path, _) = op.fail_if_err(
        "sign",
        sideloader
            .sign_app(
                path,
                Some(team.clone()),
                true,
                Some(async |progress| {
                    let _ = op.progress("sign", 0.2 + (progress as f32 * 0.8));
                    // without this, the browser will just hang until signing is done, this lets progress updates be seen
                    yield_callback().await;
                }),
                None,
                None,
            )
            .await
            .map_err(|e| AppError::from(e)),
    )?;

    Ok(signed_app_path)
}
