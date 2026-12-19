use crate::{
    IDEVICE, SIDELOADER,
    app_op_helpers::{download_internal, install_app_internal, yield_to_browser},
    operation::WasmOperationUpdateEmitter,
    zip::{export_ipa, extract_ipa_to_vfs},
};
use idevice::{
    IdeviceService, house_arrest::HouseArrestClient, installation_proxy::InstallationProxyClient,
};
use iloader_core::{
    altsource::get_altsource_download_url,
    error::{AppError, WasmError},
    operation::Operation,
    place_pairing::{get_sidestore_info, place_file},
    sideload::sign_app,
};
use isideload::sideload::application::SpecialApp;
use js_sys::{Array, Uint8Array};
use std::sync::Mutex;
use tracing::info;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, Url};

#[wasm_bindgen]
pub async fn import_operation() -> Result<(), WasmError> {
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
    install_app_internal(&op, buffer).await?;
    Ok(())
}

#[wasm_bindgen]
pub async fn sideload_operation(download_url: String, altsource: bool) -> Result<(), WasmError> {
    let emitter = WasmOperationUpdateEmitter {};
    let op = Operation::new("install_sidestore".to_string(), &emitter);
    let op_name = "install_sidestore".to_string();

    op.start("download")?;
    let download = if altsource {
        let proxied_url = format!(
            "https://worker.nabdev.workers.dev/?url={}",
            urlencoding::encode(&download_url)
        );
        op.fail_if_err(
            "download",
            get_altsource_download_url(&proxied_url)
                .await
                .map_err(AppError::from),
        )?
    } else {
        download_url
    };
    let bytes = download_internal(&op, op_name, &download).await?;

    op.move_on("download", "sign")?;

    let special = install_app_internal(&op, bytes.to_vec()).await?;

    if let Some(special) = special
        && (special == SpecialApp::SideStore || special == SpecialApp::SideStoreLc)
    {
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

        let house_arrest = HouseArrestClient::connect(provider).await.map_err(|e| {
            AppError::DeviceComsWithMessage(
                "Failed to connect to house arrest client".into(),
                e.to_string(),
            )
        })?;

        let mut installation_proxy =
            InstallationProxyClient::connect(provider)
                .await
                .map_err(|e| {
                    AppError::DeviceComsWithMessage(
                        "Failed to connect to installation proxy".into(),
                        e.to_string(),
                    )
                })?;

        let sidestore_info: Option<iloader_core::place_pairing::PairingAppInfo> = op.fail_if_err(
            "pairing",
            get_sidestore_info(&mut installation_proxy, special == SpecialApp::SideStoreLc).await,
        )?;

        if let Some(info) = sidestore_info {
            op.fail_if_err(
                "pairing",
                place_file(
                    &device_info.pairing,
                    house_arrest,
                    info.bundle_id,
                    info.path,
                )
                .await,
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
    }

    Ok(())
}

#[wasm_bindgen]
pub async fn export_operation(download_url: String, altsource: bool) -> Result<(), WasmError> {
    let emitter = WasmOperationUpdateEmitter {};
    let op = Operation::new("export".to_string(), &emitter);
    let op_name = "export".to_string();

    op.start("download")?;
    let download = if altsource {
        let proxied_url = format!(
            "https://worker.nabdev.workers.dev/?url={}",
            urlencoding::encode(&download_url)
        );
        op.fail_if_err(
            "download",
            get_altsource_download_url(&proxied_url)
                .await
                .map_err(AppError::from),
        )?
    } else {
        download_url
    };
    let bytes = download_internal(&op, op_name, &download).await?;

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
    anchor.set_download("Signed.ipa");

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
