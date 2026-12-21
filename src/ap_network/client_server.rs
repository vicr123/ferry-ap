use crate::ap_network::{BouncePacket, NetworkVersion};
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize)]
#[serde(tag = "cmd", rename_all = "PascalCase")]
pub enum ClientServerPacket {
    Connect(ConnectPacket),
    ConnectUpdate(ConnectUpdatePacket),
    Sync,
    Get(GetPacket),
    SetNotify(SetNotifyPacket),
    GetDataPackage(GetDataPackagePacket),
    Set(SetPacket),
    LocationScouts(LocationScoutsPacket),
    LocationChecks(LocationChecksPacket),
    Bounce(BouncePacket)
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
pub struct ConnectUpdatePacket {
    pub items_handling: u8,
    pub tags: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct GetPacket {
    pub keys: Vec<String>,

    #[serde(flatten)]
    pub extra: Value,
}

#[derive(Debug, Deserialize)]
pub struct SetNotifyPacket {
    pub keys: Vec<String>
}

#[derive(Debug, Deserialize)]
pub struct GetDataPackagePacket {
    pub games: Vec<String>
}

#[derive(Debug, Deserialize)]
pub struct SetPacket {
    pub key: String,
    pub default: Value,
    pub want_reply: bool,
    pub operations: Vec<DataStorageOperation>,

    #[serde(flatten)]
    pub extra: Value,
}

#[derive(Debug, Deserialize)]
pub struct DataStorageOperation {
    pub operation: DataStorageOperationOpcode,
    pub value: Value
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataStorageOperationOpcode {
    Replace,
    Default,
    Add,
    Mul,
    Pow,
    Mod,
    Floor,
    Ceil,
    Max,
    Min,
    And,
    Or,
    Xor,
    LeftShift,
    RightShift,
    Remove,
    Pop,
    Update
}

#[derive(Debug, Deserialize)]
pub struct LocationScoutsPacket {
    pub locations: Vec<i64>,
    pub create_as_hint: u8
}

#[derive(Debug, Deserialize)]
pub struct LocationChecksPacket {
    pub locations: Vec<i64>
}
