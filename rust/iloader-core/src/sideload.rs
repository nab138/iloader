use std::path::PathBuf;

use idevice::provider::IdeviceProvider;
use isideload::{
    dev::devices::DevicesApi,
    sideload::sideloader::Sideloader,
    util::{callbacks::MaxCertsCallback, device::IdeviceInfo},
};
use tracing::info;

use crate::{error::AppError, operation::Operation};

pub fn get_download_url(live_container: bool, nightly: bool) -> String {
    let url = if live_container {
        if nightly {
            "https://github.com/LiveContainer/LiveContainer/releases/download/nightly/LiveContainer+SideStore.ipa"
        } else {
            "https://github.com/LiveContainer/LiveContainer/releases/latest/download/LiveContainer+SideStore.ipa"
        }
    } else if nightly {
        "https://github.com/SideStore/SideStore/releases/download/nightly/SideStore.ipa"
    } else {
        "https://github.com/SideStore/SideStore/releases/latest/download/SideStore.ipa"
    };
    url.to_string()
}

pub async fn sign_and_install_app<F, Fut, C>(
    op: &Operation<'_>,
    sideloader: &mut Sideloader<C>,
    device_provider: &impl IdeviceProvider,
    path: PathBuf,
    yield_callback: F,
) -> Result<(), AppError>
where
    F: Fn() -> Fut,
    Fut: Future<Output = ()>,
    C: MaxCertsCallback,
{
    let _ = op.progress("sign", 0.15);

    let team = sideloader.get_team().await?;

    let device_info = op.fail_if_err(
        "sign",
        IdeviceInfo::from_device(device_provider)
            .await
            .map_err(|e| AppError::from(e)),
    )?;

    op.fail_if_err(
        "sign",
        sideloader
            .get_dev_session()
            .ensure_device_registered(&team, &device_info.name, &device_info.udid, None)
            .await
            .map_err(|e| AppError::from(e)),
    )?;

    let _ = op.progress("sign", 0.2);

    let (signed_app_path, _) = op.fail_if_err(
        "sign",
        sideloader
            .sign_app(
                path,
                Some(team.clone()),
                false,
                Some(async |progress| {
                    let _ = op.progress("sign", 0.2 + (progress as f32 * 0.8));
                    // without this, the browser will just hang until signing is done, this lets progress updates be seen
                    yield_callback().await;
                }),
            )
            .await
            .map_err(|e| AppError::from(e)),
    )?;

    op.move_on("sign", "install")?;

    info!("Transferring App...");

    op.fail_if_err(
        "install",
        isideload::sideload::install::install_app(device_provider, &signed_app_path, |progress| {
            let _ = op.progress("install", progress as f32 / 100.0);
        })
        .await
        .map_err(|e| AppError::from(e)),
    )?;

    let _ = isideload_vfs::fs::remove_dir_all(signed_app_path);

    op.complete("install")?;

    Ok(())
}

pub async fn sign_app<F, Fut, C>(
    op: &Operation<'_>,
    sideloader: &mut Sideloader<C>,
    path: PathBuf,
    yield_callback: F,
) -> Result<PathBuf, AppError>
where
    F: Fn() -> Fut,
    Fut: Future<Output = ()>,
    C: MaxCertsCallback,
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
                false,
                Some(async |progress| {
                    let _ = op.progress("sign", 0.2 + (progress as f32 * 0.8));
                    // without this, the browser will just hang until signing is done, this lets progress updates be seen
                    yield_callback().await;
                }),
            )
            .await
            .map_err(|e| AppError::from(e)),
    )?;

    Ok(signed_app_path)
}
