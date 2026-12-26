use anyhow::anyhow;
use flate2::read::ZlibDecoder;
use serde::{Deserialize, Serialize};
use serde_pickle::{DeOptions, Value};
use std::collections::HashMap;
use thiserror::Error;
use tracing::log::error;

#[derive(Deserialize, Debug)]
pub struct Multiworld {
    pub race_mode: u8,
    pub slot_data: HashMap<i64, Value>,
    pub slot_info: HashMap<i64, SlotInfo>,
    pub connect_names: HashMap<String, (u8, i64)>,
    pub locations: HashMap<i64, HashMap<i64, Location>>,
    pub server_options: ServerOptions,
    pub precollected_items: HashMap<i64, Box<[i64]>>,
    pub precollected_hints: HashMap<i64, Box<[i64]>>,
    pub version: (i64, i64, i64),
    pub minimum_versions: MinimumVersions,
    pub seed_name: String,
    pub spheres: Box<[HashMap<i64, Box<[i64]>>]>,
    pub datapackage: HashMap<String, DataPackage>,
}

#[derive(Deserialize, Debug)]
#[serde(from = "(i64, i64, i64)")]
pub struct Location {
    pub item: i64,
    pub receiving_player: i64,
    pub item_flags: i64,
}

impl From<(i64, i64, i64)> for Location {
    fn from((item, receiving_player, item_flags): (i64, i64, i64)) -> Self {
        Self { item, receiving_player, item_flags }
    }
}

#[derive(Deserialize, Debug)]
#[serde(try_from = "(String, String, Box<[i64]>, Box<[i64]>)")]
pub struct SlotInfo {
    pub player_name: String,
    pub game: String,
    pub r#type: SlotType,
}

#[derive(Debug, Clone)]
#[repr(u8)]
pub enum SlotType {
    Spectator,
    Player,
    Group { group_members: Box<[i64]> },
}

impl TryFrom<(String, String, Box<[i64]>, Box<[i64]>)> for SlotInfo {
    type Error = anyhow::Error;

    fn try_from(
        (player_name, game, r#type, group_members): (String, String, Box<[i64]>, Box<[i64]>),
    ) -> Result<Self, Self::Error> {
        Ok(Self {
            player_name,
            game,
            r#type: match r#type.first() {
                Some(0) => SlotType::Spectator,
                Some(1) => SlotType::Player,
                Some(2) => SlotType::Group { group_members },
                Some(x) => return Err(anyhow!("Invalid slot type: {}", x)),
                None => return Err(anyhow!("Invalid slot type: empty")),
            },
        })
    }
}

#[derive(Deserialize, Serialize, Debug, Copy, Clone, sqlx::Type, Eq, PartialEq)]
#[sqlx(type_name = "collect_release_modes", rename_all = "kebab-case")]
#[serde(rename_all = "kebab-case")]
pub enum ReleaseCollectMode {
    Auto,
    Enabled,
    AutoEnabled,
    Disabled,
    Goal
}

#[derive(Deserialize, Serialize, Debug, Copy, Clone, sqlx::Type, Eq, PartialEq)]
#[sqlx(type_name = "countdown_modes", rename_all = "kebab-case")]
#[serde(rename_all = "kebab-case")]
pub enum CountdownMode {
    Auto,
    Enabled,
    Disabled
}

#[derive(Deserialize, Serialize, Debug, Copy, Clone, sqlx::Type, Eq, PartialEq)]
#[sqlx(type_name = "remaining_modes", rename_all = "kebab-case")]
#[serde(rename_all = "kebab-case")]
pub enum RemainingMode {
    Goal,
    Enabled,
    Disabled
}

#[derive(Deserialize, Debug)]
pub struct ServerOptions {
    pub password: Option<String>,
    pub server_password: Option<String>,
    pub release_mode: ReleaseCollectMode,
    pub collect_mode: ReleaseCollectMode,
    pub countdown_mode: CountdownMode,
    pub remaining_mode: RemainingMode,
    pub location_check_points: i64,
    pub hint_cost: i64,
    pub disable_item_cheat: bool,
}

#[derive(Deserialize, Debug)]
pub struct MinimumVersions {
    pub server: (u8, u8, u8),
    pub clients: HashMap<i64, (u8, u8, u8)>,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct DataPackage {
    pub item_name_groups: HashMap<String, Box<[String]>>,
    pub item_name_to_id: HashMap<String, i64>,
    pub location_name_groups: HashMap<String, Box<[String]>>,
    pub location_name_to_id: HashMap<String, i64>,
    pub checksum: String,
}

#[derive(Debug, Error)]
pub enum MultiworldError {
    #[error("Parse error: {0}")]
    ParseError(#[from] MultiworldParseError),
}

#[derive(Debug, Error)]
pub enum MultiworldParseError {
    #[error("Invalid version")]
    InvalidVersion,
    #[error("IO error: {0}")]
    IoError(std::io::Error),
    #[error("Deserialization error: {0}")]
    DeserializationError(#[from] serde_pickle::Error),
}
impl Multiworld {
    pub fn new_from_archipelago_file(archipelago_file: &[u8]) -> Result<Self, MultiworldError> {
        let version = archipelago_file
            .get(0)
            .ok_or(MultiworldParseError::InvalidVersion)?;
        if *version != 3 {
            return Err(MultiworldParseError::InvalidVersion)?;
        }

        let decoder = ZlibDecoder::new(&archipelago_file[1..]);
        let unpickled = serde_pickle::de::from_reader::<_, Multiworld>(
            decoder,
            DeOptions::new().keep_restore_state(),
        )
        .map_err(|e| {
            error!("Failed to deserialize multiworld: {}", e);
            MultiworldParseError::DeserializationError(e)
        })?;

        Ok(unpickled)
    }
}
