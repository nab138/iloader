// Jackson Coxson
//
// iOS 27 let a device initiate pairing to a computer instead of
// the other way around. The computer advertises an
// `_remotepairing-pairable-host._tcp` mDNS service. The device connects to the
// advertised port and drives the rppairing conversation, with this side acting
// as the SRP server/accessory. We generate and display a PIN that the user
// types into the device.

use std::{
    net::{AddrParseError, IpAddr, Ipv4Addr, SocketAddr, SocketAddrV6},
    time::Duration,
};

use idevice::{
    IdeviceError,
    lockdown::LockdownClient,
    remote_pairing::{
        PAIRABLE_HOST_SERVICE_TYPE, PairableHost, PairableHostInfo, PeerDevice,
        RemotePairingClient, RpPairingFile, RpPairingSocket, connect_tls_psk_tunnel_native,
    },
    rsd::RsdHandshake,
    tcp::{adapter::Adapter, handle::AdapterHandle},
};
use iloader_core::{
    device::{ConnectionType, DeviceInfo, DeviceInfoWithPairing},
    error::AppError,
    pairing::host_label,
};
use isideload::util::storage::SideloadingStorage;
use mdns_sd::{ResolvedService, ScopedIp, ServiceDaemon, ServiceEvent, ServiceInfo};
use rootcause::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{Emitter, Manager, State};
use tauri_plugin_store::StoreExt;
use tokio::net::{TcpListener, TcpStream};
use tokio_util::sync::CancellationToken;
use tracing::{debug, error, info, warn};

use crate::{CancelMutex, DeviceMutex, WirelessDeviceMutex};

const REMOTE_PAIRING: &str = "_remotepairing._tcp.local.";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(4);
const BROWSE_TIMEOUT: Duration = Duration::from_secs(6);

#[derive(Serialize, Deserialize)]
#[serde(remote = "PeerDevice")]
pub struct PeerDeviceDef {
    pub account_id: String,
    pub alt_irk: Vec<u8>,
    pub model: String,
    pub name: String,
    pub remotepairing_udid: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct StoredDevice {
    #[serde(with = "PeerDeviceDef")]
    peer_device: PeerDevice,
    pairing_file: Vec<u8>,
    version: String,
    build: String,
}

#[tauri::command]
pub async fn list_wireless_devices(app: tauri::AppHandle) -> Result<Vec<DeviceInfo>, AppError> {
    let store = app
        .store("wireless_pairing.json")
        .map_err(|e| AppError::Misc(e.to_string()))?;
    let stored_devices: Vec<StoredDevice> = store
        .get("paired_devices")
        .and_then(|v| {
            v.as_array().map(|devices| {
                devices
                    .iter()
                    .filter_map(|device| serde_json::from_value(device.clone()).ok())
                    .collect()
            })
        })
        .unwrap_or_default();
    let device_infos = stored_devices
        .into_iter()
        .map(|stored| DeviceInfo {
            name: stored.peer_device.name,
            udid: stored.peer_device.remotepairing_udid,
            connection_type: ConnectionType::WirelesslyPaired,
            version: stored.version,
            build: stored.build,
            model: stored.peer_device.model,
        })
        .collect();
    Ok(device_infos)
}

#[tauri::command]
pub async fn reconnect_wireless_device(
    device_info: DeviceInfo,
    device_state: State<'_, DeviceMutex>,
    wireless_device_state: State<'_, WirelessDeviceMutex>,
    app: tauri::AppHandle,
) -> Result<DeviceInfo, AppError> {
    let store = app
        .store("wireless_pairing.json")
        .map_err(|e| AppError::Misc(e.to_string()))?;

    let stored_devices: Vec<StoredDevice> = store
        .get("paired_devices")
        .and_then(|v| {
            v.as_array().map(|devices| {
                devices
                    .iter()
                    .filter_map(|device| serde_json::from_value(device.clone()).ok())
                    .collect()
            })
        })
        .unwrap_or_default();

    let stored_device = stored_devices
        .into_iter()
        .find(|stored| stored.peer_device.remotepairing_udid == device_info.udid)
        .ok_or_else(|| AppError::Misc("Stored device not found".into()))?;

    let mut rppairing = RpPairingFile::from_bytes(&stored_device.pairing_file)
        .map_err(|_| AppError::Misc("Failed to parse RPPairing".into()))?;

    let sideloading_storage = isideload::util::storage::new_storage();

    let (handle, handshake) = connect_wireless(
        &sideloading_storage,
        &mut rppairing,
        &stored_device.peer_device,
    )
    .await?;

    // let mut lockdown = handshake
    //     .connect::<LockdownClient>(&mut handle)
    //     .await
    //     .map_err(|e| AppError::WirelessPairing(e.to_string()))?;

    // let version_value = lockdown
    //     .get_value(Some("ProductVersion"), None)
    //     .await
    //     .map_err(|e| {
    //         error!(
    //             "Failed to fetch ProductVersion for {}: {e:?}",
    //             stored_device.peer_device.remotepairing_udid
    //         );
    //         AppError::DeviceComsWithMessage("Failed to fetch ProductVersion".into(), e.to_string())
    //     })?;
    // TODO: Update the version if it has changed

    let device_info_with_pairing = DeviceInfoWithPairing {
        info: device_info.clone(),
        pairing: stored_device.pairing_file,
    };

    {
        let mut guard = device_state.lock().await;
        *guard = Some(device_info_with_pairing);
    }

    {
        let mut guard = wireless_device_state.lock().await;
        *guard = Some((handle, handshake));
    }

    Ok(device_info)
}

#[tauri::command]
pub async fn reset_wireless_pairing(
    app: tauri::AppHandle,
    device_state: State<'_, DeviceMutex>,
    wireless_device_state: State<'_, WirelessDeviceMutex>,
) -> Result<(), AppError> {
    let store = app
        .store("wireless_pairing.json")
        .map_err(|e| AppError::Misc(e.to_string()))?;
    store.delete("paired_devices");

    {
        let mut guard = device_state.lock().await;
        *guard = None;
    }

    {
        let mut guard = wireless_device_state.lock().await;
        *guard = None;
    }

    Ok(())
}

#[tauri::command]
pub async fn connect_new_wireless(
    window: tauri::Window,
    app: tauri::AppHandle,
    cancel_state: State<'_, CancelMutex>,
    device_state: State<'_, DeviceMutex>,
    wireless_device_state: State<'_, WirelessDeviceMutex>,
) -> Result<DeviceInfo, AppError> {
    let token = tokio_util::sync::CancellationToken::new();
    {
        let mut guard = cancel_state.lock().await;
        if let Some(old) = guard.replace(token.clone()) {
            old.cancel();
        }
    }

    let store = app
        .store("wireless_pairing.json")
        .map_err(|e| AppError::Misc(e.to_string()))?;

    let sideloading_storage = isideload::util::storage::new_storage();
    let (peer_device, mut pairing) =
        wireless_pairing(&app, &sideloading_storage, &window, token.clone()).await?;

    let (mut handle, mut handshake) =
        connect_wireless(&sideloading_storage, &mut pairing, &peer_device).await?;
    if !token.is_cancelled() {
        let mut guard = cancel_state.lock().await;
        *guard = None;
    }

    let mut lockdown = handshake
        .connect::<LockdownClient>(&mut handle)
        .await
        .map_err(|e| AppError::WirelessPairing(e.to_string()))?;

    let model_value = lockdown
        .get_value(Some("ProductType"), None)
        .await
        .map_err(|e| {
            error!(
                "Failed to fetch ProductType for {}: {e:?}",
                peer_device.remotepairing_udid
            );
            AppError::DeviceComsWithMessage("Failed to fetch ProductType".into(), e.to_string())
        })?;

    let model = model_value.as_string().ok_or_else(|| {
        error!(
            "Model for {} was not a string",
            peer_device.remotepairing_udid
        );
        AppError::DeviceComs("Model was not a string".into())
    })?;

    let version_value = lockdown
        .get_value(Some("ProductVersion"), None)
        .await
        .map_err(|e| {
            error!(
                "Failed to fetch ProductVersion for {}: {e:?}",
                peer_device.remotepairing_udid
            );
            AppError::DeviceComsWithMessage("Failed to fetch ProductVersion".into(), e.to_string())
        })?;

    let version = version_value.as_string().ok_or_else(|| {
        error!(
            "ProductVersion for {} was not a string",
            peer_device.remotepairing_udid
        );
        AppError::DeviceComs("Product version was not a string".into())
    })?;

    let build_value = lockdown
        .get_value(Some("BuildVersion"), None)
        .await
        .map_err(|e| {
            error!(
                "Failed to fetch BuildVersion for {}: {e:?}",
                peer_device.remotepairing_udid
            );
            AppError::DeviceComsWithMessage("Failed to fetch BuildVersion".into(), e.to_string())
        })?;

    let build = build_value.as_string().ok_or_else(|| {
        error!(
            "BuildVersion for {} was not a string",
            peer_device.remotepairing_udid
        );
        AppError::DeviceComs("Build version was not a string".into())
    })?;

    let mut stored_devices: Vec<Value> = store
        .get("paired_devices")
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .into_iter()
        .filter(|device| {
            if let Ok(stored_device) = serde_json::from_value::<StoredDevice>(device.clone()) {
                stored_device.peer_device.remotepairing_udid != peer_device.remotepairing_udid
            } else {
                false
            }
        })
        .collect();

    stored_devices.push(
        serde_json::to_value(StoredDevice {
            peer_device: peer_device.clone(),
            pairing_file: pairing.to_bytes(),
            build: build.to_string(),
            version: version.to_string(),
        })
        .map_err(|e| AppError::Misc(e.to_string()))?,
    );

    store.set("paired_devices", stored_devices);

    let device_info = DeviceInfo {
        name: peer_device.name,
        udid: peer_device.remotepairing_udid,
        connection_type: ConnectionType::WirelesslyPaired,
        version: version.to_string(),
        build: build.to_string(),
        model: model.to_string(),
    };

    let device_info_with_pairing = DeviceInfoWithPairing {
        info: device_info.clone(),
        pairing: pairing.to_bytes(),
    };

    {
        let mut guard = device_state.lock().await;
        *guard = Some(device_info_with_pairing);
    }

    {
        let mut guard = wireless_device_state.lock().await;
        *guard = Some((handle, handshake));
    }

    info!("Paired succesfully!");

    Ok(device_info)
}

async fn connect_wireless(
    store: &dyn SideloadingStorage,
    pairing: &mut RpPairingFile,
    peer_device: &PeerDevice,
) -> Result<(AdapterHandle, RsdHandshake), Report> {
    let alt_irk = pairing
        .alt_irk
        .as_ref()
        .ok_or_else(|| AppError::WirelessPairing("pairing file has no alt_irk".into()))?;

    let addresses = find_remote_pairing(alt_irk)
        .await
        .ok_or(AppError::WirelessPairing("Device not found".into()))?;

    let mut control = RemotePairingClient::new(
        RpPairingSocket::new(addresses.connect().await?),
        &host_label(store, &peer_device.remotepairing_udid)?,
    );
    control
        .attempt_pair_verify()
        .await
        .map_err(|e| AppError::WirelessPairing(e.to_string()))?;
    control
        .validate_pairing(pairing)
        .await
        .map_err(|e| AppError::WirelessPairing(e.to_string()))?;

    let tunnel_port = control
        .create_tcp_listener()
        .await
        .map_err(|e| AppError::WirelessPairing(e.to_string()))?;
    debug!("device is listening for a tunnel on {tunnel_port}");
    let tunnel = connect_tls_psk_tunnel_native(
        addresses
            .connect_to(tunnel_port)
            .await
            .map_err(|e| AppError::WirelessPairing(e.to_string()))?,
        control.encryption_key(),
    )
    .await
    .map_err(|e| AppError::WirelessPairing(e.to_string()))?;

    let client_ip = tunnel
        .info
        .client_address
        .parse()
        .map_err(|e: AddrParseError| AppError::WirelessPairing(e.to_string()))?;
    let server_ip = tunnel
        .info
        .server_address
        .parse()
        .map_err(|e: AddrParseError| AppError::WirelessPairing(e.to_string()))?;
    // let mtu = tunnel.info.mtu as usize;
    let rsd_port = tunnel.info.server_rsd_port;

    let adapter = Adapter::new(Box::new(tunnel.into_inner()), client_ip, server_ip);
    let mut handle = adapter.to_async_handle();

    let handshake = RsdHandshake::new(
        handle
            .connect(rsd_port)
            .await
            .map_err(|e| AppError::WirelessPairing(e.to_string()))?,
    )
    .await?;

    Ok((handle, handshake))
}

async fn wireless_pairing(
    app: &tauri::AppHandle,
    storage: &dyn SideloadingStorage,
    window: &tauri::Window,
    cancel: CancellationToken,
) -> Result<(PeerDevice, RpPairingFile), Report> {
    let name = "iloader-next".to_string();
    let model = "Mac17,7".to_string();

    let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0))
        .await
        .context("failed to bind TCP listener")?;
    let port = listener.local_addr().context("no local addr")?.port();

    let pairing_file_path = app.path().app_data_dir()?.join("host_pairing_file.plist");
    let pairing_file = RpPairingFile::read_from_file(&pairing_file_path).await;

    let mut pairing_file = pairing_file.unwrap_or_else(|_| {
        warn!("Stored host pairing file not found or invalid, generating a new one");
        let pairing_file = RpPairingFile::generate(&name);
        pairing_file
    });

    pairing_file.write_to_file(pairing_file_path).await?;

    let mut host_info = PairableHostInfo::generate(&name, &model);
    if let Some(alt_irk) = storage.retrieve_data("host_alt_irk")? {
        host_info.alt_irk = match alt_irk.as_slice().try_into() {
            Ok(irk) => irk,
            Err(_) => {
                warn!("Stored host alt_irk is invalid, generating a new one");
                storage.store_data("host_alt_irk", &host_info.alt_irk.as_ref())?;
                host_info.alt_irk
            }
        };
    } else {
        storage.store_data("host_alt_irk", &host_info.alt_irk.as_ref())?;
    }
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

    info!("Paired with device: {}", peer_device.remotepairing_udid);

    Ok((peer_device, pairing_file))
}

pub struct Addresses(SocketAddr);

impl Addresses {
    pub fn one(ip: IpAddr, port: u16) -> Self {
        Self(SocketAddr::new(ip, port))
    }

    pub async fn connect(&self) -> Result<TcpStream, IdeviceError> {
        self.connect_port(None).await
    }

    pub async fn connect_to(&self, port: u16) -> Result<TcpStream, IdeviceError> {
        self.connect_port(Some(port)).await
    }

    async fn connect_port(&self, port: Option<u16>) -> Result<TcpStream, IdeviceError> {
        let mut address = self.0;
        if let Some(port) = port {
            address.set_port(port);
        }

        debug!("connecting to {address}");
        match tokio::time::timeout(CONNECT_TIMEOUT, TcpStream::connect(address)).await {
            Ok(Ok(stream)) => Ok(stream),
            Ok(Err(e)) => Err(IdeviceError::Socket(e)),
            Err(_) => Err(IdeviceError::Socket(std::io::ErrorKind::TimedOut.into())),
        }
    }
}

pub async fn find_remote_pairing(alt_irk: &[u8]) -> Option<Addresses> {
    browse(REMOTE_PAIRING, |service| {
        let identifier = service.get_property_val_str("identifier")?;
        let auth_tag = service.get_property_val_str("authTag")?;
        if PeerDevice::validate_auth_tag(alt_irk, identifier, auth_tag) {
            address(service)
        } else {
            None
        }
    })
    .await
}

async fn browse<T>(
    service_type: &str,
    mut pick: impl FnMut(&ResolvedService) -> Option<T>,
) -> Option<T> {
    let daemon = ServiceDaemon::new().ok()?;
    let receiver = daemon.browse(service_type).ok()?;
    let deadline = tokio::time::Instant::now() + BROWSE_TIMEOUT;

    let found = loop {
        match tokio::time::timeout_at(deadline, receiver.recv_async()).await {
            Ok(Ok(ServiceEvent::ServiceResolved(service))) => {
                debug!("resolved {}", service.fullname);
                if let Some(found) = pick(&service) {
                    break Some(found);
                }
            }
            Ok(Ok(_)) => {}
            Ok(Err(_)) | Err(_) => break None,
        }
    };

    let _ = daemon.shutdown();
    found
}

fn address(service: &ResolvedService) -> Option<Addresses> {
    let port = service.port;
    service.addresses.iter().next().map(|ip| {
        Addresses(match ip {
            ScopedIp::V6(v6) => {
                SocketAddr::V6(SocketAddrV6::new(*v6.addr(), port, 0, v6.scope_id().index))
            }
            ip => SocketAddr::new(ip.to_ip_addr(), port),
        })
    })
}
