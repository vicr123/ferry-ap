use thiserror::Error;
use crate::multiworld_parsing::MultiworldError;

pub mod multiworld_parsing;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Multiworld error: {0}")]
    MultiworldError(#[from] MultiworldError)
}