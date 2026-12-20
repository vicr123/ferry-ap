use crate::multiworld_parsing::{ReleaseCollectMode, RemainingMode, SlotType};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fmt::Debug;

#[derive(Debug, Deserialize)]
#[serde(tag = "cmd", rename_all = "PascalCase")]
pub enum ClientServerPacket {
    Connect(ConnectPacket),
    ConnectUpdate,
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

#[derive(Debug, Serialize)]
#[serde(tag = "cmd", rename_all = "PascalCase")]
pub enum ServerClientPacket {
    RoomInfo(RoomInfoPacket),
    ConnectionRefused(ConnectionRefusedPacket),
    Connected(ConnectedPacket),
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(into = "NetworkVersionProxy")]
pub struct NetworkVersion {
    major: i64,
    minor: i64,
    build: i64,
}

#[derive(Serialize)]
pub struct NetworkVersionProxy {
    major: i64,
    minor: i64,
    build: i64,
    class: String,
}

impl From<NetworkVersion> for NetworkVersionProxy {
    fn from(value: NetworkVersion) -> Self {
        Self {
            major: value.major,
            minor: value.minor,
            build: value.build,
            class: "Version".into(),
        }
    }
}

impl NetworkVersion {
    pub fn new(major: i64, minor: i64, build: i64) -> Self {
        Self {
            major,
            minor,
            build,
        }
    }
}

#[derive(Debug, Serialize, Clone)]
#[serde(into = "PermissionsProxy")]
pub struct Permissions {
    pub release: ReleaseCollectMode,
    pub collect: ReleaseCollectMode,
    pub remaining: RemainingMode,
}

#[derive(Debug, Serialize)]
struct PermissionsProxy {
    release: u8,
    collect: u8,
    remaining: u8,
}

impl From<Permissions> for PermissionsProxy {
    fn from(value: Permissions) -> Self {
        Self {
            release: match value.release {
                ReleaseCollectMode::Auto => 0b110,
                ReleaseCollectMode::Enabled => 0b001,
                ReleaseCollectMode::AutoEnabled => 0b111,
                ReleaseCollectMode::Disabled => 0b000,
                ReleaseCollectMode::Goal => 0b010,
            },
            collect: match value.collect {
                ReleaseCollectMode::Auto => 0b110,
                ReleaseCollectMode::Enabled => 0b001,
                ReleaseCollectMode::AutoEnabled => 0b111,
                ReleaseCollectMode::Disabled => 0b000,
                ReleaseCollectMode::Goal => 0b010,
            },
            remaining: match value.remaining {
                RemainingMode::Enabled => 0b001,
                RemainingMode::Disabled => 0b000,
                RemainingMode::Goal => 0b010,
            },
        }
    }
}

#[derive(Debug, Serialize)]
pub struct RoomInfoPacket {
    pub version: NetworkVersion,
    pub generator_version: NetworkVersion,
    pub tags: Vec<String>,
    pub password: bool,
    pub permissions: Permissions,
    pub hint_cost: i64,
    pub location_check_points: i64,
    pub games: Vec<String>,
    pub datapackage_checksums: HashMap<String, String>,
    pub seed_name: String,
    pub time: f64,
}

impl Into<ServerClientPacket> for RoomInfoPacket {
    fn into(self) -> ServerClientPacket {
        ServerClientPacket::RoomInfo(self)
    }
}

#[derive(Debug, Serialize)]
pub struct ConnectionRefusedPacket {
    pub errors: Vec<ConnectionRefusalReason>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "PascalCase")]
pub enum ConnectionRefusalReason {
    InvalidSlot,
    InvalidGame,
    IncompatibleVersion,
    InvalidPassword,
    InvalidItemsHandling,
}

impl Into<ServerClientPacket> for ConnectionRefusedPacket {
    fn into(self) -> ServerClientPacket {
        ServerClientPacket::ConnectionRefused(self)
    }
}

#[derive(Debug, Serialize)]
pub struct ConnectedPacket {
    pub team: i64,
    pub slot: i64,
    pub players: Vec<NetworkPlayer>,
    pub missing_locations: Vec<i64>,
    pub checked_locations: Vec<i64>,
    pub slot_data: HashMap<String, Value>,
    pub slot_info: HashMap<i64, NetworkSlot>,
    pub hint_points: i64,
}

#[derive(Debug, Serialize, Clone)]
#[serde(into = "NetworkPlayerProxy")]
pub struct NetworkPlayer {
    pub team: i64,
    pub slot: i64,
    pub alias: String,
    pub name: String,
}

#[derive(Serialize)]
struct NetworkPlayerProxy {
    pub team: i64,
    pub slot: i64,
    pub alias: String,
    pub name: String,
    pub class: String,
}

impl From<NetworkPlayer> for NetworkPlayerProxy {
    fn from(value: NetworkPlayer) -> Self {
        Self {
            team: value.team,
            slot: value.slot,
            alias: value.alias,
            name: value.name,
            class: "NetworkPlayer".into(),
        }
    }
}

#[derive(Debug, Serialize, Clone)]
#[serde(into = "NetworkSlotProxy")]
pub struct NetworkSlot {
    pub name: String,
    pub game: String,
    pub slot_type: SlotType,
}

#[derive(Serialize)]
struct NetworkSlotProxy {
    pub name: String,
    pub game: String,
    pub slot_type: i64,
    pub group_members: Vec<i64>,
    pub class: String,
}

impl From<NetworkSlot> for NetworkSlotProxy {
    fn from(value: NetworkSlot) -> Self {
        NetworkSlotProxy {
            name: value.name,
            game: value.game,
            slot_type: match value.slot_type {
                SlotType::Spectator => 0,
                SlotType::Player => 1,
                SlotType::Group { .. } => 2,
            },
            group_members: match value.slot_type {
                SlotType::Group { group_members } => group_members.to_vec(),
                _ => vec![],
            },
            class: "NetworkSlot".into(),
        }
    }
}

impl Into<ServerClientPacket> for ConnectedPacket {
    fn into(self) -> ServerClientPacket {
        ServerClientPacket::Connected(self)
    }
}
