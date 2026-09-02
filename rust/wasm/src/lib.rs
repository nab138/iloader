mod local_storage;
mod logging;
mod operation;
mod webusb;
mod zip;

use std::sync::{Mutex, OnceLock};

use idevice::{IdeviceService, lockdown::LockdownClient, provider::IdeviceProvider};
use iloader_core::{
    account::{Account, CertificateInfo},
    device::{ConnectionType, DeviceInfo, DeviceInfoWithPairing},
    error::{AppError, WasmError},
    operation::Operation,
    pairing::pairing_file,
    place_pairing::{get_sidestore_info, place_file},
    sideload::{get_download_url, sign_and_install_app, sign_app},
};
use isideload::{
    anisette::remote_v3::RemoteV3AnisetteProvider,
    auth::{
        apple_account::{TwoFactorCallbackParams, TwoFactorCallbackResponse},
        builder::AppleAccountBuilder,
    },
    dev::developer_session::DeveloperSession,
    sideload::{SideloaderBuilder, sideloader::Sideloader},
    util::storage::SideloadingStorage,
};
use js_sys::{Array, Uint8Array};
use netmuxd::usb::provider::UsbMuxProvider;
use rootcause::{Report, report};
use tokio_util::sync::CancellationToken;
use tracing::info;
use tracing_subscriber::{Layer, Registry, layer::SubscriberExt, util::SubscriberInitExt};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, Url, console};

use crate::{
    local_storage::LocalStorage,
    operation::WasmOperationUpdateEmitter,
    webusb::get_webusb_provider,
    zip::{export_ipa, extract_ipa_to_vfs},
};

static IDEVICE: OnceLock<Mutex<Option<(UsbMuxProvider, DeviceInfoWithPairing)>>> = OnceLock::new();
static CANCEL_TOKEN: OnceLock<Mutex<Option<CancellationToken>>> = OnceLock::new();
static SIDELOADER: OnceLock<Mutex<Option<(Sideloader, Account)>>> = OnceLock::new();

#[wasm_bindgen(inline_js = r#"
export async function download_with_progress_js(url, on_progress) {
    const response = await fetch(url);
    if (!response.ok) {
        throw new Error(`Failed to download, status: ${response.status}`);
    }
    const contentLen = response.headers.get("content-length");
    const total = contentLen ? parseInt(contentLen, 10) : 0;
    const reader = response.body.getReader();
    let chunks = [];
    let loaded = 0;
    while(true) {
        const {done, value} = await reader.read();
        if (done) break;
        chunks.push(value);
        loaded += value.length;
        if (total > 0) {
            on_progress(loaded / total);
        }
    }
    const result = new Uint8Array(loaded);
    let offset = 0;
    for (let chunk of chunks) {
        result.set(chunk, offset);
        offset += chunk.length;
    }
    return result;
}
"#)]
extern "C" {
    #[wasm_bindgen(catch)]
    async fn download_with_progress_js(
        url: &str,
        on_progress: &js_sys::Function,
    ) -> Result<JsValue, JsValue>;
}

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
pub async fn get_devices() -> Result<JsValue, WasmError> {
    let provider_res = get_webusb_provider("iloader-web").await;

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
pub fn get_selected_device() -> Result<Option<DeviceInfo>, WasmError> {
    let mutex = IDEVICE.get_or_init(|| Mutex::new(None));
    let device_guard = mutex
        .lock()
        .map_err(|e| AppError::Misc(format!("Failed to acquire mutex: {e:?}")))?;

    let device_info = device_guard.as_ref().map(|(_, info)| info.clone());

    match device_info {
        Some(info) => Ok(Some(info.info)),
        None => Ok(None),
    }
}

#[wasm_bindgen]
pub async fn login(
    email: String,
    password: String,
    anisette_server: String,
    two_factor_callback: js_sys::Function,
) -> Result<(), WasmError> {
    let storage = Box::new(LocalStorage::new()?);
    let anisette_url = if !anisette_server.starts_with("http") {
        format!("https://{}", anisette_server)
    } else {
        anisette_server
    };
    let anisette_provider = RemoteV3AnisetteProvider::default()?
        .set_websocket_proxy(Some("https://worker.nabdev.workers.dev/?url=".into()))?
        .set_storage(storage.clone())
        .set_url(&anisette_url);
    let mut account = AppleAccountBuilder::new(&email)
        .anisette_provider(anisette_provider)
        .proxy_url("https://worker.nabdev.workers.dev/?url=".into())
        // ignore error about futures being sent between threads, it doesn't happen when compiling for wasm
        .login(
            &password,
            async |params: TwoFactorCallbackParams| -> Result<TwoFactorCallbackResponse, Report> {
                let promise: js_sys::Promise = two_factor_callback
                    .call1(&JsValue::NULL, &serde_wasm_bindgen::to_value(&params)?)
                    .map_err(|e| report!("{:?}", e).context("Failed to send 2FA code to frontend"))?
                    .dyn_into()
                    .map_err(|e| report!("{:?}", e).context("Failed to get 2FA code promise"))?;

                let value = wasm_bindgen_futures::JsFuture::from(promise)
                    .await
                    .map_err(|e| {
                        report!("{:?}", e).context("Failed to await sending 2FA code to frontend")
                    })?;
                Ok(serde_wasm_bindgen::from_value::<TwoFactorCallbackResponse>(
                    value,
                )?)
            },
        )
        .await?;
    let dev_session = DeveloperSession::from_account(&mut account).await?;

    let sideloader = SideloaderBuilder::new(dev_session, email.to_lowercase())
        .machine_name("iloader".into())
        .storage(storage)
        // .max_certs_behavior(MaxCertsBehavior::Prompt(Box::new(max_certs_callback)))
        .build();

    let sideloader_mutex = SIDELOADER.get_or_init(|| Mutex::new(None));
    *sideloader_mutex.lock().unwrap() = Some((sideloader, Account::from_account(&account)?));

    Ok(())
}

#[wasm_bindgen]
pub async fn logged_in_as() -> Result<Option<Account>, WasmError> {
    let sideloader_mutex = SIDELOADER.get_or_init(|| Mutex::new(None));
    let sideloader = sideloader_mutex.lock().unwrap();
    if let Some((_, account)) = sideloader.as_ref() {
        Ok(Some(account.clone()))
    } else {
        Ok(None)
    }
}

#[wasm_bindgen]
pub async fn install_app_operation() -> Result<(), WasmError> {
    let emitter = WasmOperationUpdateEmitter {};
    let op = Operation::new("sideload".to_string(), &emitter);
    op.start("sign")?;
    let window = op.fail_if_err(
        "sign",
        web_sys::window().ok_or_else(|| AppError::Misc("No window object".into())),
    )?;
    let document = op.fail_if_err(
        "sign",
        window
            .document()
            .ok_or_else(|| AppError::Misc("No document object".into())),
    )?;
    let input = op.fail_if_err(
        "sign",
        document
            .create_element("input")
            .map_err(|e| AppError::Misc(format!("Failed to create input element: {e:?}"))),
    )?;
    let file = op.fail_if_err(
        "sign",
        input
            .dyn_into::<web_sys::HtmlInputElement>()
            .map_err(|e| AppError::Misc(format!("Failed to cast to HtmlInputElement: {e:?}"))),
    )?;

    file.set_type("file");
    file.set_accept(".ipa,application/zip");

    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        let closure = Closure::once_into_js(move |_: web_sys::Event| {
            let _ = resolve.call0(&JsValue::NULL);
        });
        file.set_onchange(Some(closure.unchecked_ref()));
    });

    file.click();

    op.fail_if_err(
        "sign",
        JsFuture::from(promise)
            .await
            .map_err(|e| AppError::Misc(format!("Failed to wait for file selection: {e:?}"))),
    )?;

    let file_list = op.fail_if_err(
        "sign",
        file.files()
            .ok_or_else(|| AppError::Misc("No files selected".into())),
    )?;
    let first_file = op.fail_if_err(
        "sign",
        file_list
            .get(0)
            .ok_or_else(|| AppError::Misc("No file selected".into())),
    )?;

    let array_buffer = op.fail_if_err(
        "sign",
        JsFuture::from(first_file.array_buffer())
            .await
            .map_err(|e| AppError::Misc(format!("Failed to read file as array buffer: {e:?}"))),
    )?;
    let uint8_array = js_sys::Uint8Array::new(&array_buffer);
    let mut buffer = vec![0; uint8_array.length() as usize];
    uint8_array.copy_to(&mut buffer);
    install_app_internal(&op, buffer).await
}

#[wasm_bindgen]
pub async fn install_sidestore_operation(
    nightly: bool,
    live_container: bool,
) -> Result<(), WasmError> {
    let emitter = WasmOperationUpdateEmitter {};
    let op = Operation::new("install_sidestore".to_string(), &emitter);
    let op_name = "install_sidestore".to_string();

    let bytes = download_internal(&op, op_name, nightly, live_container).await?;

    op.move_on("download", "sign")?;

    install_app_internal(&op, bytes.to_vec()).await?;

    op.start("pairing")?;

    let device_provider_mutex = IDEVICE.get_or_init(|| Mutex::new(None));
    let device_provider_lock = op.fail_if_err(
        "pairing",
        device_provider_mutex
            .lock()
            .map_err(|e| AppError::Misc(format!("Failed to lock idevice mutex: {e:?}"))),
    )?;
    let (provider, device_info) = op.fail_if_err(
        "pairing",
        device_provider_lock
            .as_ref()
            .ok_or_else(|| AppError::Misc("No device provider available".into())),
    )?;

    let sidestore_info = op.fail_if_err(
        "pairing",
        get_sidestore_info(provider, live_container).await,
    )?;

    if let Some(info) = sidestore_info {
        op.fail_if_err(
            "pairing",
            place_file(&device_info.pairing, provider, info.bundle_id, info.path).await,
        )?;
    } else {
        op.fail(
            "pairing",
            AppError::HouseArrest(
                "SideStore's not found".into(),
                "The device did not report SideStore's bundle ID as installed".into(),
            )
            .into(),
        )?;
    }

    op.complete("pairing")?;

    Ok(())
}

#[wasm_bindgen]
pub async fn export_sidestore_operation(
    nightly: bool,
    live_container: bool,
) -> Result<(), WasmError> {
    let emitter = WasmOperationUpdateEmitter {};
    let op = Operation::new("export".to_string(), &emitter);
    let op_name = "export".to_string();

    let bytes = download_internal(&op, op_name, nightly, live_container).await?;

    op.move_on("download", "sign")?;

    let sideloader_mutex = SIDELOADER.get_or_init(|| Mutex::new(None));
    let mut sideloader_lock = op.fail_if_err(
        "sign",
        sideloader_mutex
            .lock()
            .map_err(|e| AppError::Misc(format!("Failed to lock sideloader mutex: {e:?}"))),
    )?;

    let (sideloader, _) = op.fail_if_err(
        "sign",
        sideloader_lock
            .as_mut()
            .ok_or_else(|| AppError::Misc("Not logged in".into())),
    )?;

    let _ = op.progress("sign", 0.05);

    let path = op.fail_if_err("sign", extract_ipa_to_vfs(&bytes, "/"))?;

    let signed_path = sign_app(&op, sideloader, path, async || {
        yield_to_browser().await;
    })
    .await?;

    op.move_on("sign", "export")?;

    let signed_bytes = op.fail_if_err(
        "export",
        export_ipa(&signed_path)
            .map_err(|e| AppError::Misc(format!("Failed to export signed app as IPA: {e:?}"))),
    )?;

    info!(
        "Exported signed IPA with size: {} bytes",
        signed_bytes.len()
    );

    // prompt the user to download the IPA file
    let window = op.fail_if_err(
        "export",
        web_sys::window().ok_or_else(|| AppError::Misc("No window object".into())),
    )?;
    let document = op.fail_if_err(
        "export",
        window
            .document()
            .ok_or_else(|| AppError::Misc("No document object".into())),
    )?;
    let uint8_array = Uint8Array::from(signed_bytes.as_slice());

    let parts = Array::new();
    parts.push(&uint8_array);

    let options = BlobPropertyBag::new();
    options.set_type("application/octet-stream");

    let blob = op.fail_if_err(
        "export",
        Blob::new_with_u8_array_sequence_and_options(&parts, &options).map_err(|e| {
            AppError::Misc(format!(
                "Failed to create Blob from signed IPA bytes: {:?}",
                e
            ))
        }),
    )?;

    let url = Url::create_object_url_with_blob(&blob)
        .map_err(|e| AppError::Misc(format!("Failed to create object URL from Blob: {:?}", e)))?;

    let anchor = op.fail_if_err(
        "export",
        document
            .create_element("a")
            .map_err(|e| AppError::Misc(format!("Failed to create anchor element: {:?}", e)))
            .and_then(|el| {
                el.dyn_into::<HtmlAnchorElement>()
                    .map_err(|e| AppError::Misc(format!("Failed to cast anchor element: {:?}", e)))
            }),
    )?;

    anchor.set_href(&url);
    anchor.set_download(if live_container {
        if nightly {
            "SideStore+LC-nightly-signed.ipa"
        } else {
            "SideStore+LC-signed.ipa"
        }
    } else {
        if nightly {
            "SideStore-nightly-signed.ipa"
        } else {
            "SideStore-signed.ipa"
        }
    });

    op.fail_if_err(
        "export",
        anchor
            .style()
            .set_property("display", "none")
            .map_err(|e| AppError::Misc(format!("Failed to set anchor style: {:?}", e))),
    )?;

    let body = document.body().unwrap();
    op.fail_if_err(
        "export",
        body.append_child(&anchor)
            .map_err(|e| AppError::Misc(format!("Failed to append anchor to body: {:?}", e))),
    )?;

    anchor.click();

    op.fail_if_err(
        "export",
        body.remove_child(&anchor)
            .map_err(|e| AppError::Misc(format!("Failed to remove anchor from body: {:?}", e))),
    )?;

    op.fail_if_err(
        "export",
        Url::revoke_object_url(&url)
            .map_err(|e| AppError::Misc(format!("Failed to revoke object URL: {:?}", e))),
    )?;

    op.complete("export")?;

    Ok(())
}

async fn download_internal<'a>(
    op: &Operation<'a>,
    op_name: String,
    nightly: bool,
    live_container: bool,
) -> Result<Vec<u8>, AppError> {
    op.start("download")?;

    let url = get_download_url(live_container, nightly);
    let proxied_url = format!(
        "https://worker.nabdev.workers.dev/?url={}",
        urlencoding::encode(&url)
    );

    let on_progress_closure = Closure::wrap(Box::new(move |progress: f64| {
        let emitter = WasmOperationUpdateEmitter {};
        let temp_op = Operation::new(op_name.clone(), &emitter);
        let _ = temp_op.progress("download", progress as f32);
    }) as Box<dyn FnMut(f64)>);

    let result_val = op.fail_if_err(
        "download",
        download_with_progress_js(&proxied_url, on_progress_closure.as_ref().unchecked_ref())
            .await
            .map_err(|e| AppError::Misc(format!("Failed to download IPA using fetch: {:?}", e))),
    )?;

    on_progress_closure.forget();

    let uint8_array: js_sys::Uint8Array = result_val
        .dyn_into()
        .map_err(|_| AppError::Misc("Failed to cast result to Uint8Array".into()))?;
    let mut bytes = vec![0; uint8_array.length() as usize];
    uint8_array.copy_to(&mut bytes);

    Ok(bytes)
}

async fn install_app_internal<'a>(op: &Operation<'a>, buffer: Vec<u8>) -> Result<(), WasmError> {
    let sideloader_mutex = SIDELOADER.get_or_init(|| Mutex::new(None));
    let mut sideloader_lock = op.fail_if_err(
        "sign",
        sideloader_mutex
            .lock()
            .map_err(|e| AppError::Misc(format!("Failed to lock sideloader mutex: {e:?}"))),
    )?;

    let (sideloader, _) = op.fail_if_err(
        "sign",
        sideloader_lock
            .as_mut()
            .ok_or_else(|| AppError::Misc("Not logged in".into())),
    )?;

    let device_provider_mutex = IDEVICE.get_or_init(|| Mutex::new(None));
    let device_provider_lock = op.fail_if_err(
        "sign",
        device_provider_mutex
            .lock()
            .map_err(|e| AppError::Misc(format!("Failed to lock idevice mutex: {e:?}"))),
    )?;
    let (device_provider, _) = op.fail_if_err(
        "sign",
        device_provider_lock
            .as_ref()
            .ok_or_else(|| AppError::Misc("No device provider available".into())),
    )?;

    let _ = op.progress("sign", 0.05);

    let path = op.fail_if_err("sign", extract_ipa_to_vfs(&buffer, "/"))?;

    sign_and_install_app(op, sideloader, device_provider, path, async || {
        yield_to_browser().await;
    })
    .await?;

    Ok(())
}

async fn yield_to_browser() {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        web_sys::window()
            .unwrap()
            .request_animation_frame(resolve.unchecked_ref())
            .unwrap();
    });

    let _ = JsFuture::from(promise).await;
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

    let apps = iloader_core::place_pairing::installed_pairing_apps(provider).await?;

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

    iloader_core::place_pairing::place_file(&device_info.pairing, provider, bundle_id, path)
        .await?;

    Ok(())
}
