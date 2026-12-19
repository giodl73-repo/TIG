//! Shared contracts for typed asset references and revision acquisition.
#![forbid(unsafe_code)]

use git_asset_core::{
    Object,
    identity::{Error, Result},
};
use serde::{Deserialize, Serialize};

pub mod revisions;

pub const MAX_RECORD_BYTES: usize = 65_536;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    pub id: String,
    pub object: Object,
}

impl Reference {
    pub fn validate(&self) -> Result<()> {
        require(
            !self.id.is_empty() && self.id.len() <= 256 && !self.id.chars().any(char::is_control),
            "invalid reference ID",
        )?;
        require(
            self.object.bytes <= MAX_RECORD_BYTES as u64,
            "reference record byte budget",
        )
    }
}

fn require(condition: bool, message: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(Error(message.into()))
    }
}
