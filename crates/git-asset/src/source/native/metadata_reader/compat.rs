use git_asset_read_contract::{Error as StoreError, Profile};
use git_asset_store::existing::ReadCache;

use super::MetadataReader;

/// Existing SDK entry point for configured on-disk caches.
pub type CacheMetadataReader = MetadataReader<ReadCache>;

impl MetadataReader<ReadCache> {
    pub fn new(profile: Option<Profile>) -> Result<Self, StoreError> {
        Ok(Self::from_source(profile.map(ReadCache::new).transpose()?))
    }
}
