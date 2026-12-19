//! Bounded inputs and outcomes for typed revision acquisition.

use git_asset_core::Object;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Schema,
    Attachment,
    Pin,
    Missing,
    Budget,
    Identity,
    Conflict,
    Cycle,
    Selection,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Error {}

/// Reader must bound acquisition itself; errors carry no provider/parser details.
pub trait Reader {
    fn read(&mut self, expected: &Object, maximum: usize) -> Result<Vec<u8>, Error>;
}

#[derive(Clone, Copy)]
pub struct Limits {
    pub documents: usize,
    pub bytes: usize,
    pub references: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            documents: 4096,
            bytes: 64 * 1024 * 1024,
            references: 65_536,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Coverage {
    Complete,
    Partial,
}
