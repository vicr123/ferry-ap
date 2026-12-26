use crate::ap_network::{BouncePacket, ClientStatus, HintStatus, NetworkVersion};
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize)]
#[serde(tag = "cmd", rename_all = "PascalCase")]
pub enum ClientServerPacket {
    Connect(ConnectPacket),
    ConnectUpdate(ConnectUpdatePacket),
    Sync,
    LocationChecks(LocationChecksPacket),
    LocationScouts(LocationScoutsPacket),
    CreateHints(CreateHintsPacket),
    UpdateHint(UpdateHintPacket),
    StatusUpdate(StatusUpdatePacket),
    Say(SayPacket),
    GetDataPackage(GetDataPackagePacket),
    Bounce(BouncePacket),
    Get(GetPacket),
    Set(SetPacket),
    SetNotify(SetNotifyPacket),
}

#[derive(Debug, Deserialize)]
pub struct ConnectPacket {
    pub name: String,
    pub game: String,
    pub password: Option<String>,

    // AP network protocol defines slot_data as a boolean
    // APCpp omits this field...
    pub slot_data: Option<bool>,
    pub items_handling: u8,

    // AP network protocol defines UUID as a string
    // APCpp sends UUID as a number...
    pub uuid: Value,
    pub tags: Vec<String>,
    pub version: NetworkVersion,
}

#[derive(Debug, Deserialize)]
pub struct ConnectUpdatePacket {
    pub items_handling: Option<u8>,
    pub tags: Option<Vec<String>>,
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

    // AP network protocol defines default as any
    // which I guess also includes omitting the field...
    pub default: Option<Value>,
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

#[derive(Debug, Deserialize)]
pub struct CreateHintsPacket {
    pub locations: Vec<i64>,
    pub player: i64,
    pub status: HintStatus
}

#[derive(Debug, Deserialize)]
pub struct UpdateHintPacket {
    pub player: i64,
    pub location: i64,
    pub status: HintStatus
}

#[derive(Debug, Deserialize)]
pub struct StatusUpdatePacket {
    pub status: ClientStatus
}

#[derive(Debug, Deserialize)]
pub struct SayPacket {
    pub text: String
}

