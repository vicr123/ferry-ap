use std::collections::HashMap;
use std::fmt::Debug;
use serde::{Deserialize, Serialize};
use crate::multiworld_parsing::{ReleaseCollectMode, RemainingMode};

#[derive(Debug, Deserialize)]
#[serde(tag = "cmd", rename_all = "PascalCase")]
pub enum ClientServerPacket {
    Connect,
    ConnectUpdate
}

#[derive(Debug, Deserialize)]
pub struct ConnectPacket {
    name: String,
    game: String,
    password: String,
    slot_data: bool,
    items_handling: u8,
    uuid: String,
    tags: Vec<String>,
    version: NetworkVersion,
}

#[derive(Debug, Serialize)]
#[serde(tag = "cmd", rename_all = "PascalCase")]
pub enum ServerClientPacket {
    RoomInfo(RoomInfoPacket),
    ConnectionRefused
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NetworkVersion {
    major: i64,
    minor: i64,
    build: i64,
    class: String
}

impl NetworkVersion {
    pub fn new(major: i64, minor: i64, build: i64) -> Self {
        Self {
            major,
            minor,
            build,
            class: "Version".into()
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Permissions {
    pub release: ReleaseCollectMode,
    pub collect: ReleaseCollectMode,
    pub remaining: RemainingMode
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
    pub time: f64
}

impl Into<ServerClientPacket> for RoomInfoPacket {
    fn into(self) -> ServerClientPacket {
        ServerClientPacket::RoomInfo(self)
    }
}