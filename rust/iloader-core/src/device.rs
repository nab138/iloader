use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub udid: String,
    pub name: String,
    pub connection_type: ConnectionType,
    pub version: String,
    pub build: Option<String>,
    pub model: String,
}

#[derive(Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DeviceInfoWithPairing {
    pub info: DeviceInfo,
    pub pairing: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConnectionType {
    USB,
    Network,
    WebUSB,
    Unknown,
    WirelesslyPaired,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetDevicesResponse {
    pub devices: Vec<DeviceInfo>,
    pub selected: usize,
}
