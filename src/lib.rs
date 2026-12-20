use thiserror::Error;
use crate::multiworld_parsing::MultiworldError;

pub mod multiworld_parsing;
pub mod db;
pub mod util;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Multiworld error: {0}")]
    MultiworldError(#[from] MultiworldError)
}