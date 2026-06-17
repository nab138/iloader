// used https://github.com/jkcoxson/idevice_pair/ as a guide
use idevice::{
    IdeviceError, IdeviceService, RemoteXpcClient,
    core_device_proxy::CoreDeviceProxy,
    lockdown::LockdownClient,
    pairing_file::PairingFile,
    provider::IdeviceProvider,
    remote_pairing::{RemotePairingClient, RpPairingFile},
    rsd::RsdHandshake,
};
use isideload::util::storage::SideloadingStorage;
use plist_macro::{plist, plist_to_xml_bytes};
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};

use crate::{device::DeviceInfo, error::AppError};

async fn generate_lockdown_plist(
    mut pairing_file: PairingFile,
    device: &DeviceInfo,
    provider: &dyn IdeviceProvider,
) -> Result<plist::Value, AppError> {
    pairing_file.udid = Some(device.udid.clone());

    let mut lc = LockdownClient::connect(provider).await.map_err(|e| {
        AppError::DeviceComsWithMessage("Failed to connect to lockdown".into(), e.to_string())
    })?;

    lc.start_session(&pairing_file).await.map_err(|e| {
        AppError::DeviceComsWithMessage("Failed to start lockdown session".into(), e.to_string())
    })?;

    lc.set_value(
        "EnableWifiDebugging",
        true.into(),
        Some("com.apple.mobile.wireless_lockdown"),
    )
    .await
    .map_err(|e| {
        AppError::LockdownPairing("Failed to enable wifi debugging".into(), e.to_string())
    })?;

    plist::Value::from_reader_xml(std::io::Cursor::new(pairing_file.serialize().map_err(
        |e| AppError::LockdownPairing("Failed to serialize pairing file".into(), e.to_string()),
    )?))
    .map_err(|e| {
        AppError::LockdownPairing(
            "Failed to parse pairing file as plist".into(),
            e.to_string(),
        )
    })
}

async fn generate_rppairing_plist(
    provider: &dyn IdeviceProvider,
) -> Result<(plist::Value, Vec<u8>), IdeviceError> {
    let bytes = generate_rppairing(provider, "iloader").await?.to_bytes();
    let plist = plist::Value::from_reader_xml(std::io::Cursor::new(&bytes))
        .map_err(|e| IdeviceError::InternalError(format!("Invalid RPPairing plist: {}", e)))?;
    Ok((plist, bytes))
}

async fn generate_rppairing(
    provider: &dyn IdeviceProvider,
    hostname: &str,
) -> Result<RpPairingFile, IdeviceError> {
    info!("Connecting to CoreDeviceProxy...");
    let proxy = CoreDeviceProxy::connect(provider).await?;
    let rsd_port = proxy.tunnel_info().server_rsd_port;
    info!("CDTunnel established, RSD port {rsd_port}");

    info!("Starting TCP stack...");
    let adapter = proxy.create_software_tunnel()?;
    let mut adapter = adapter.to_async_handle();

    info!("Performing RSD handshake...");
    let rsd_stream = adapter.connect(rsd_port).await?;
    let handshake = RsdHandshake::new(rsd_stream).await?;
    info!("RSD: {} services", handshake.services.len());
    let tunnel_service = handshake
        .services
        .get("com.apple.internal.dt.coredevice.untrusted.tunnelservice")
        .ok_or_else(|| IdeviceError::InternalError("Untrusted tunnel service not found".into()))?;

    info!("Connecting to untrusted tunnel service...");
    let tunnel_service_stream = adapter.connect(tunnel_service.port).await?;
    let mut remote_xpc = RemoteXpcClient::new(tunnel_service_stream).await?;
    remote_xpc.do_handshake().await?;
    let _ = remote_xpc.recv_root().await;

    info!("Starting RPPairing...");
    info!("(You may need to tap Trust on the device)");
    let mut pairing_file = RpPairingFile::generate(hostname);
    let mut pairing_client = RemotePairingClient::new(remote_xpc, hostname);
    pairing_client
        .connect(&mut pairing_file, async || "000000".to_string())
        .await?;

    info!("Connecting to untrusted tunnel service again...");
    let tunnel_service_stream = adapter.connect(tunnel_service.port).await?;
    let mut remote_xpc = RemoteXpcClient::new(tunnel_service_stream).await?;
    remote_xpc.do_handshake().await?;
    let _ = remote_xpc.recv_root().await;
    let mut pairing_client = RemotePairingClient::new(remote_xpc, hostname);
    pairing_client
        .connect(&mut pairing_file, async || "000000".to_string())
        .await?;

    Ok(pairing_file)
}

fn parse_version_component(segment: Option<&str>) -> u32 {
    segment
        .and_then(|s| {
            let digits: String = s.chars().take_while(|c| c.is_ascii_digit()).collect();
            if digits.is_empty() {
                None
            } else {
                digits.parse().ok()
            }
        })
        .unwrap_or(0)
}

pub async fn pairing_file(
    storage: &dyn SideloadingStorage,
    pairing: PairingFile,
    device: &dyn IdeviceProvider,
    device_info: &DeviceInfo,
    cancel: CancellationToken,
) -> Result<Vec<u8>, AppError> {
    let lockdown_plist = tokio::select! {
        _ = cancel.cancelled() => {
            return Err(AppError::Canceled("Pairing".into()));
        }
        res = generate_lockdown_plist(pairing, device_info, device) => res?
    };

    // rppairing is 17.4+
    if is_ios_version_below(device_info.version.as_str(), 17, 4) {
        let lockdown_dict = lockdown_plist.as_dictionary().cloned().ok_or_else(|| {
            AppError::LockdownPairing(
                "Lockdown plist was not a dictionary".into(),
                "Invalid lockdown plist".into(),
            )
        })?;
        return Ok(plist_to_xml_bytes(&lockdown_dict));
    }

    let cache_key = format!("rppairing_file_{}", device_info.udid);

    let cached_rppairing = storage.retrieve_data(&cache_key).map_err(|e| {
        AppError::Storage("Failed to get RPPairing from storage".into(), e.to_string())
    })?;

    let rppairing_plist = if let Some(cached) = cached_rppairing {
        match plist::Value::from_reader_xml(std::io::Cursor::new(&cached)) {
            Ok(plist) => plist,
            Err(e) => {
                warn!(
                    "Cached RPPairing is invalid for device {}, regenerating: {}",
                    device_info.name, e
                );

                let (generated_plist, generated_bytes) = tokio::select! {
                    _ = cancel.cancelled() => {
                        return Err(AppError::Canceled("Pairing".into()));
                    }
                    res = generate_rppairing_plist(device) => {
                        res.map_err(|e| AppError::RemotePairing(e.to_string()))?
                    }
                };

                storage
                    .store_data(&cache_key, &generated_bytes)
                    .map_err(|e| {
                        AppError::Storage("Failed to store RPPairing".into(), e.to_string())
                    })?;

                generated_plist
            }
        }
    } else {
        info!("Generating new RPPairing for device {}", device_info.name);

        let (generated_plist, generated_bytes) = tokio::select! {
            _ = cancel.cancelled() => {
                return Err(AppError::Canceled("Pairing".into()));
            }
            res = generate_rppairing_plist(device) => {
                res.map_err(|e| AppError::RemotePairing(e.to_string()))?
            }
        };

        storage
            .store_data(&cache_key, &generated_bytes)
            .map_err(|e| AppError::Storage("Failed to store RPPairing".into(), e.to_string()))?;

        generated_plist
    };

    if cancel.is_cancelled() {
        return Err(AppError::Canceled("Pairing".into()));
    }

    let pairing_plist = plist!(dict {
        :< lockdown_plist,
        :< rppairing_plist,
    });

    Ok(plist_to_xml_bytes(&pairing_plist))
}

fn is_ios_version_below(version: &str, target_major: u32, target_minor: u32) -> bool {
    let mut parts = version.split('.');
    let major = parse_version_component(parts.next());
    let minor = parse_version_component(parts.next());
    (major, minor) < (target_major, target_minor)
}
