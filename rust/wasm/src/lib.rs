mod account;
mod app_op_helpers;
mod app_ops;
mod devices;
mod local_storage;
mod logging;
mod operation;
mod pairing;
mod webusb;
mod zip;

use std::sync::{Mutex, OnceLock};

use iloader_core::{
    account::{Account, CertificateInfo},
    device::DeviceInfoWithPairing,
    error::{AppError, WasmError},
};
use isideload::{
    sideload::sideloader::Sideloader,
    util::callbacks::{ExtensionsBehaviorCallbackBox, MaxCertsCallbackBox},
};
use netmuxd::usb::provider::UsbMuxProvider;
use tokio_util::sync::CancellationToken;
use tracing_subscriber::{Layer, Registry, layer::SubscriberExt, util::SubscriberInitExt};
use wasm_bindgen::prelude::*;

pub static IDEVICE: OnceLock<Mutex<Option<(UsbMuxProvider, DeviceInfoWithPairing)>>> =
    OnceLock::new();
pub static CANCEL_TOKEN: OnceLock<Mutex<Option<CancellationToken>>> = OnceLock::new();
pub static SIDELOADER: OnceLock<
    Mutex<
        Option<(
            Sideloader<MaxCertsCallbackBox, ExtensionsBehaviorCallbackBox>,
            Account,
        )>,
    >,
> = OnceLock::new();

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
    let _ = isideload::init();
    isideload_vfs::set_vfs(Box::new(isideload_vfs::memory::MemoryVfs::new()));

    let wasm_layer =
        (logging::WasmLoggingLayer {}).with_filter(tracing_subscriber::filter::LevelFilter::INFO);

    Registry::default().with(wasm_layer).init();
}

#[wasm_bindgen]
pub async fn get_certificates() -> Result<Vec<CertificateInfo>, WasmError> {
    let sideloader_mutex = SIDELOADER.get_or_init(|| Mutex::new(None));
    let mut sideloader_lock = sideloader_mutex
        .lock()
        .map_err(|e| AppError::Misc(format!("Failed to lock sideloader mutex: {e:?}")))?;

    let (sideloader, _) = sideloader_lock
        .as_mut()
        .ok_or_else(|| AppError::NotLoggedIn)?;

    let certificates = iloader_core::account::get_certificates(sideloader).await?;

    Ok(certificates)
}

#[wasm_bindgen]
pub async fn revoke_certificate(serial_number: String) -> Result<(), WasmError> {
    let sideloader_mutex = SIDELOADER.get_or_init(|| Mutex::new(None));
    let mut sideloader_lock = sideloader_mutex
        .lock()
        .map_err(|e| AppError::Misc(format!("Failed to lock sideloader mutex: {e:?}")))?;

    let (sideloader, _) = sideloader_lock
        .as_mut()
        .ok_or_else(|| AppError::NotLoggedIn)?;

    iloader_core::account::revoke_certificate(serial_number, sideloader).await?;

    Ok(())
}
