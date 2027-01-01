// used https://github.com/jkcoxson/idevice_pair/ as a guide
use idevice::{
    IdeviceError, IdeviceService,
    lockdown::LockdownClient,
    pairing_file::PairingFile,
    provider::IdeviceProvider,
    remote_pairing::{RemotePairingLockdownService, RpPairingFile},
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

    if lc
        .set_value(
            "EnableWifiDebugging",
            true.into(),
            Some("com.apple.mobile.wireless_lockdown"),
        )
        .await
        .is_err()
    {
        warn!("Failed to set EnableWifiDebugging");
    }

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
    storage: &Box<dyn SideloadingStorage>,
    udid: &str,
) -> Result<(plist::Value, Vec<u8>), IdeviceError> {
    let hostname =
        host_label(storage, udid).map_err(|e| IdeviceError::InternalError(e.to_string()))?;
    let bytes = generate_rppairing(provider, &hostname).await?.to_bytes();
    let plist = plist::Value::from_reader_xml(std::io::Cursor::new(&bytes))
        .map_err(|e| IdeviceError::InternalError(format!("Invalid RPPairing plist: {}", e)))?;
    Ok((plist, bytes))
}

async fn generate_rppairing(
    provider: &dyn IdeviceProvider,
    hostname: &str,
) -> Result<RpPairingFile, IdeviceError> {
    let service = RemotePairingLockdownService::connect(provider).await?;
    let mut client = service.into_client(hostname).expect("no socket");

    let mut pairing_file = RpPairingFile::generate(hostname);
    client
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
    storage: &Box<dyn SideloadingStorage>,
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
                    res = generate_rppairing_plist(device, storage, &device_info.udid) => {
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
            res = generate_rppairing_plist(device, storage, &device_info.udid) => {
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

fn new_host_label() -> String {
    let id = uuid::Uuid::new_v4().simple().to_string();
    format!("iloader-{}", &id[..6])
}

fn host_label_key(udid: &str) -> String {
    format!("rppairing_host_label_{udid}")
}

pub fn host_label(storage: &Box<dyn SideloadingStorage>, udid: &str) -> Result<String, AppError> {
    let key = host_label_key(udid);
    if let Some(value) = storage.retrieve_data(&key).map_err(|e| {
        AppError::Storage(
            "Failed to get pairing hostname from storage".into(),
            e.to_string(),
        )
    })? {
        return String::from_utf8(value).map_err(|e| {
            AppError::Storage("Stored pairing hostname is invalid".into(), e.to_string())
        });
    }

    let hostname = new_host_label();
    storage
        .store_data(&key, hostname.as_bytes())
        .map_err(|e| AppError::Storage("Failed to store pairing hostname".into(), e.to_string()))?;
    Ok(hostname)
}
