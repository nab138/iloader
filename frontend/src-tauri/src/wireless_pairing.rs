// Jackson Coxson
//
// iOS 27 let a device initiate pairing to a computer instead of
// the other way around. The computer advertises an
// `_remotepairing-pairable-host._tcp` mDNS service. The device connects to the
// advertised port and drives the rppairing conversation, with this side acting
// as the SRP server/accessory. We generate and display a PIN that the user
// types into the device.

use std::net::Ipv4Addr;

use idevice::remote_pairing::{
    PAIRABLE_HOST_SERVICE_TYPE, PairableHost, PairableHostInfo, PeerDevice, RpPairingFile,
    RpPairingSocket,
};
use iloader_core::error::AppError;
use mdns_sd::{ServiceDaemon, ServiceInfo};
use rootcause::prelude::*;
use tauri::{Emitter, State};
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;
use tracing::info;

use crate::{CancelMutex, DeviceMutex};

#[tauri::command]
pub async fn initiate_wireless_pairing(
    window: tauri::Window,
    cancel_state: State<'_, CancelMutex>,
    device_state: State<'_, DeviceMutex>,
) -> Result<(), AppError> {
    let token = tokio_util::sync::CancellationToken::new();
    {
        let mut guard = cancel_state.lock().await;
        if let Some(old) = guard.replace(token.clone()) {
            old.cancel();
        }
    }
    let (peer_device, pairing) = wireless_pairing(&window, token.clone()).await?;

    if !token.is_cancelled() {
        let mut guard = cancel_state.lock().await;
        *guard = None;
    }

    info!("Paired succesfully!");

    Ok(())
}

async fn wireless_pairing(
    window: &tauri::Window,
    cancel: CancellationToken,
) -> Result<(PeerDevice, RpPairingFile), Report> {
    let name = "iloader-next".to_string();
    let model = "Mac17,7".to_string();

    // Bind first so we can advertise the real port.
    let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0))
        .await
        .context("failed to bind TCP listener")?;
    let port = listener.local_addr().context("no local addr")?.port();

    // Our persistent-ish identity. A real consumer should persist both the
    // pairing file and `host_info.alt_irk` across runs so already-paired devices
    // keep recognizing this host; this PoC regenerates them each run.
    let mut pairing_file = RpPairingFile::generate(&name);
    let host_info = PairableHostInfo::generate(&name, &model);
    // host_info.allows_pinless_pairing = true;
    let service_identifier = pairing_file.identifier.clone();

    let mdns = ServiceDaemon::new().context("failed to create mDNS daemon")?;
    mdns.set_service_name_len_max(30)
        .context("failed to raise service name length limit")?;
    let hostname = format!("idevice-{}.local.", &service_identifier[..8]);
    let txt = host_info.mdns_txt_records(&service_identifier);
    let properties: Vec<(&str, &str)> = txt.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    let service_info = ServiceInfo::new(
        PAIRABLE_HOST_SERVICE_TYPE,
        &service_identifier,
        &hostname,
        "",
        port,
        &properties[..],
    )
    .context("invalid service info")?
    .enable_addr_auto();
    mdns.register(service_info)
        .context("failed to register mDNS service")?;

    info!("Advertising {PAIRABLE_HOST_SERVICE_TYPE} as \"{name}\" ({model})");
    info!("  identifier: {service_identifier}");
    info!("  port:       {port}");
    info!("\nWaiting for a device to connect and start pairing...");

    let (stream, peer_addr) = tokio::select! {
        result = listener.accept() => {
            result.context("accept failed")?
        }
        _ = cancel.cancelled() => {
            info!("Wireless pairing cancelled");
            if let Ok(rx) = mdns.shutdown() {
                let _ = rx.recv_timeout(std::time::Duration::from_secs(2));
            }
            return Err(report!("Wireless pairing cancelled").context(AppError::Canceled("Wireless Pairing".into())).into());
        }
    };
    info!("Device connected from {peer_addr}");

    let socket = RpPairingSocket::new_device(stream);
    let mut host = PairableHost::new(socket, host_info);

    let peer_device = tokio::select! {
        result = host.accept(&mut pairing_file, |pin| {
            let window = window.clone();

            async move {
                window
                    .emit("wireless-pin", pin)
                    .expect("Failed to emit wireless-pin event");
            }
        }) => {
            result.context("pairing failed")?
        }

        _ = cancel.cancelled() => {
            info!("Wireless pairing cancelled");

            if let Ok(rx) = mdns.shutdown() {
                let _ = rx.recv_timeout(std::time::Duration::from_secs(2));
            }

            return Err(report!("Wireless pairing cancelled").context(AppError::Canceled("Wireless Pairing".into())).into());
        }
    };

    if let Ok(rx) = mdns.shutdown() {
        let _ = rx.recv_timeout(std::time::Duration::from_secs(2));
    }

    info!("Paired with device:");
    info!("  name:  {}", peer_device.name);
    info!("  model: {}", peer_device.model);
    info!("  udid:  {}", peer_device.remotepairing_udid);

    Ok((peer_device, pairing_file))
}
