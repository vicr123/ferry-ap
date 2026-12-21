pub mod client_server;
pub mod server_client;

use crate::multiworld_parsing::{ReleaseCollectMode, RemainingMode};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt::Debug;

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

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct BouncePacket {
    pub teams: Option<Vec<i64>>,
    pub games: Option<Vec<String>>,
    pub slots: Option<Vec<i64>>,
    pub tags: Option<Vec<String>>,

    #[serde(default)]
    pub operator: BounceOperator,
    pub data: Value
}

#[derive(Debug, Deserialize, Serialize, Default, Clone)]
#[serde(rename_all = "snake_case")]
pub enum BounceOperator {
    Or,
    And,

    #[default]
    Legacy
}