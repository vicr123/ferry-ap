use flate2::read::ZlibDecoder;
use serde::{Deserialize, Serialize};
use serde_pickle::Value;
use std::collections::HashMap;
use std::rc::Rc;
use thiserror::Error;

#[derive(Deserialize, Debug)]
pub struct Multiworld {
    race_mode: u8,
    slot_data: HashMap<i64, Value>,
    slot_info: HashMap<i64, Value>,
    connect_names: HashMap<String, (u8, u8)>,
    locations: HashMap<i64, HashMap<i64, Location>>,
    precollected_items: HashMap<i64, Box<[i64]>>,
    precollected_hints: HashMap<i64, Box<[i64]>>,
    version: (u8, u8, u8),
    minimum_versions: MinimumVersions,
    seed_name: String,
    spheres: Box<[HashMap<i64, Box<[i64]>>]>,
    datapackage: HashMap<String, DataPackage>
}

#[derive(Deserialize, Debug)]
pub struct Location(i64, i64, i64);

#[derive(Deserialize, Debug)]
pub struct ServerOptions {
    password: Option<String>,
    location_check_points: i64,
    hint_cost: i64,
}

#[derive(Deserialize, Debug)]
pub struct MinimumVersions {
    server: (u8, u8, u8),
    clients: HashMap<i64, (u8, u8, u8)>,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct DataPackage {
    item_name_groups: HashMap<String, Box<[String]>>,
    item_name_to_id: HashMap<String, i64>,
    location_name_groups: HashMap<String, Box<[String]>>,
    location_name_to_id: HashMap<String, i64>,
    checksum: String
}

#[derive(Debug, Error)]
pub enum MultiworldError {
    #[error("Parse error: {0}")]
    ParseError(#[from] MultiworldParseError)
}

#[derive(Debug, Error)]
pub enum MultiworldParseError {
    #[error("Invalid version")]
    InvalidVersion,
    #[error("IO error: {0}")]
    IoError(std::io::Error),
    #[error("Deserialization error: {0}")]
    DeserializationError(#[from] serde_pickle::Error)
}
impl Multiworld {
    pub fn new_from_archipelago_file(archipelago_file: &[u8]) -> Result<Self, MultiworldError> {
        let version = archipelago_file.get(0).ok_or(MultiworldParseError::InvalidVersion)?;
        if *version != 3 {
            return Err(MultiworldParseError::InvalidVersion)?;
        }

        let decoder = ZlibDecoder::new(&archipelago_file[1..]);
        let unpickled = serde_pickle::de::from_reader::<_, Multiworld>(decoder, Default::default()).map_err(|e| MultiworldParseError::DeserializationError(e))?;

        Ok(unpickled)
    }
}