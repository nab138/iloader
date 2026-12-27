use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::wasm_bindgen;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[wasm_bindgen(getter_with_clone)]
pub struct DeviceInfo {
    pub udid: String,
    pub name: String,
    pub connection_type: ConnectionType,
    pub version: String,
    pub build: String,
    pub model: String,
}

#[derive(Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DeviceInfoWithPairing {
    pub info: DeviceInfo,
    pub pairing: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[wasm_bindgen]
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
