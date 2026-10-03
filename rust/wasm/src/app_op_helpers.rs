use crate::{IDEVICE, SIDELOADER, operation::WasmOperationUpdateEmitter, zip::extract_ipa_to_vfs};
use iloader_core::{
    error::{AppError, WasmError},
    operation::Operation,
    sideload::{get_download_url, sign_and_install_app},
};
use std::sync::Mutex;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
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

pub async fn download_internal<'a>(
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

pub async fn install_app_internal<'a>(
    op: &Operation<'a>,
    buffer: Vec<u8>,
) -> Result<(), WasmError> {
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
    let (device_provider, device_info) = op.fail_if_err(
        "sign",
        device_provider_lock
            .as_ref()
            .ok_or_else(|| AppError::Misc("No device provider available".into())),
    )?;

    let _ = op.progress("sign", 0.05);

    let path = op.fail_if_err("sign", extract_ipa_to_vfs(&buffer, "/"))?;

    sign_and_install_app(
        op,
        sideloader,
        &device_info.info,
        device_provider,
        path,
        async || {
            yield_to_browser().await;
        },
    )
    .await?;

    Ok(())
}

pub async fn yield_to_browser() {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        web_sys::window()
            .unwrap()
            .request_animation_frame(resolve.unchecked_ref())
            .unwrap();
    });

    let _ = JsFuture::from(promise).await;
}
