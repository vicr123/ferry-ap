use thiserror::Error;
use crate::multiworld_parsing::MultiworldError;

pub mod multiworld_parsing;
pub mod db;
pub mod util;
pub mod word_list;
pub mod ap_network;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Multiworld error: {0}")]
    MultiworldError(#[from] MultiworldError)
}