pub mod client_server;
pub mod server_client;
pub mod print_json;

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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub teams: Option<Vec<i64>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub games: Option<Vec<String>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub slots: Option<Vec<i64>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,

    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operator: Option<BounceOperator>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>
}

#[derive(Debug, Deserialize, Serialize, Default, Clone)]
#[serde(rename_all = "snake_case")]
pub enum BounceOperator {
    Or,
    And,

    #[default]
    Legacy
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(try_from = "i64", into = "i64")]
pub enum HintStatus {
    Unspecified,
    NoPriority,
    Avoid,
    Priority,
    Found
}

impl TryFrom<i64> for HintStatus {
    type Error = anyhow::Error;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(HintStatus::Unspecified),
            10 => Ok(HintStatus::NoPriority),
            20 => Ok(HintStatus::Avoid),
            30 => Ok(HintStatus::Priority),
            40 => Ok(HintStatus::Found),
            _ => Err(anyhow::anyhow!("Invalid HintStatus value: {}", value))
        }
    }
}

impl From<HintStatus> for i64 {
    fn from(value: HintStatus) -> Self {
        match value {
            HintStatus::Unspecified => 0,
            HintStatus::NoPriority => 10,
            HintStatus::Avoid => 20,
            HintStatus::Priority => 30,
            HintStatus::Found => 40
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(try_from = "i64", into = "i64")]
pub enum ClientStatus {
    Unknown,
    Connected,
    Ready,
    Playing,
    Goal
}

impl TryFrom<i64> for ClientStatus {
    type Error = anyhow::Error;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(ClientStatus::Unknown),
            5 => Ok(ClientStatus::Connected),
            10 => Ok(ClientStatus::Ready),
            20 => Ok(ClientStatus::Playing),
            30 => Ok(ClientStatus::Goal),
            _ => Err(anyhow::anyhow!("Invalid ClientStatus value: {}", value))
        }
    }
}

impl From<ClientStatus> for i64 {
    fn from(value: ClientStatus) -> Self {
        match value {
            ClientStatus::Unknown => {0}
            ClientStatus::Connected => {5}
            ClientStatus::Ready => {10}
            ClientStatus::Playing => {20}
            ClientStatus::Goal => {30}
        }
    }
}