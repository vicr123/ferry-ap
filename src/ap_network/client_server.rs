use crate::ap_network::NetworkVersion;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(tag = "cmd", rename_all = "PascalCase")]
pub enum ClientServerPacket {
    Connect(ConnectPacket),
    ConnectUpdate,
    Get(GetPacket),
    SetNotify(SetNotifyPacket),
    GetDataPackage(GetDataPackagePacket)
}

#[derive(Debug, Deserialize)]
pub struct ConnectPacket {
    pub name: String,
    pub game: String,
    pub password: Option<String>,
    pub slot_data: bool,
    pub items_handling: u8,
    pub uuid: String,
    pub tags: Vec<String>,
    pub version: NetworkVersion,
}

#[derive(Debug, Deserialize)]
pub struct GetPacket {
    pub keys: Vec<String>
}

#[derive(Debug, Deserialize)]
pub struct SetNotifyPacket {
    pub keys: Vec<String>
}

#[derive(Debug, Deserialize)]
pub struct GetDataPackagePacket {
    pub games: Vec<String>
}