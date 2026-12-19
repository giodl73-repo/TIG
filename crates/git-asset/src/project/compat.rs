use std::path::Path;

use git_asset_core::Digest;
use git_asset_store::existing::ReadCache;

use super::{EntryResult, Plan, Report, Result, prepare_with_source};

pub fn prepare(raw_profile: &[u8], manifest_path: &str) -> Result<Plan> {
    prepare_with_source(raw_profile, manifest_path, ReadCache::new)
}

impl Plan {
    pub fn run(&self, apply: bool, expected: Option<&Digest>) -> Result<Report> {
        self.run_observed(apply, expected, |_| true)
    }

    /// An explicit trusted consumer may persist progress or stop between entries.
    /// This callback is not loaded from a manifest and creates no durable journal.
    pub fn run_observed(
        &self,
        apply: bool,
        expected: Option<&Digest>,
        observe: impl FnMut(&EntryResult) -> bool,
    ) -> Result<Report> {
        self.run_observed_with_source(apply, expected, ReadCache::new, observe)
    }

    /// Explicit apply with a fresh caller-owned evidence file. No log is reused.
    pub fn run_logged(&self, expected: &Digest, path: &Path) -> Result<Report> {
        self.run_logged_observed(expected, path, |_| true)
    }

    /// Trusted caller callback runs only after the entry evidence is synced.
    /// Returning false stops the batch, retaining completed files.
    pub fn run_logged_observed(
        &self,
        expected: &Digest,
        path: &Path,
        observe: impl FnMut(&EntryResult) -> bool,
    ) -> Result<Report> {
        self.run_logged_with_source(expected, path, ReadCache::new, observe)
    }
}
