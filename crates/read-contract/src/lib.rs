//! Existing-layout read interface and records shared by Tig adapters.
//! Layout and path construction adapted from REEL e8fb31c (MIT; see NOTICE.md).
#![forbid(unsafe_code)]

use git_asset_core::{Digest, Object};
use serde::{Deserialize, Serialize};
use std::{
    io::{Read, Seek},
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Layout {
    ReelCas,
    GitLfs,
    Flat,
}
impl Layout {
    pub fn components(&self, oid: &Digest) -> Vec<String> {
        let s = oid.as_str();
        match self {
            Self::ReelCas => vec!["objects".into(), "sha256".into(), s[..2].into()],
            Self::GitLfs => vec!["objects".into(), s[..2].into(), s[2..4].into()],
            Self::Flat => vec!["objects".into()],
        }
    }
    pub fn object_path(&self, root: &Path, oid: &Digest) -> PathBuf {
        let mut path = root.to_owned();
        for part in self.components(oid) {
            path.push(part);
        }
        path.join(oid.as_str())
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    pub root: PathBuf,
    pub layout: Layout,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum RequiredProtection {
    PreventMutation,
    CooperativeImmutable,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Protection {
    WindowsSharing,
    CooperativeFileLock,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Limits {
    pub object_bytes: u64,
    pub total_bytes: u64,
    pub requests: u32,
    pub verify_millis: u64,
    pub live_readers: u32,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            object_bytes: 8 * 1024 * 1024 * 1024,
            total_bytes: 32 * 1024 * 1024 * 1024,
            requests: 1024,
            verify_millis: 30_000,
            live_readers: 128,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub places: Vec<Place>,
    pub required: RequiredProtection,
    #[serde(default)]
    pub limits: Limits,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Invalid,
    Budget,
    Missing,
    Integrity,
    Denied,
    Busy,
    Io,
    Unsupported,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Error {}
pub type Result<T> = std::result::Result<T, Error>;

/// Provider port independent of typed assets. Identity is verified before return.
pub trait ByteSource {
    type Reader: Read + Seek;
    fn open_verified(&mut self, object: &Object) -> Result<Self::Reader>;
}

/// Verified reader that retains and reports its protection for its lifetime.
pub trait ProtectedRead: Read + Seek {
    fn protection(&self) -> Protection;
}

/// Verified byte source that reports this operation's verification usage.
pub trait MeteredByteSource: ByteSource {
    fn requests(&self) -> u32;
    fn verification_bytes(&self) -> u64;
}
