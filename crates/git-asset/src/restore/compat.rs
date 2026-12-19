use std::path::Path;

use git_asset_core::Object;
use git_asset_store::existing::ReadCache;

use super::{Outcome, Result, restore_from};

pub fn restore(
    cache: &mut ReadCache,
    object: &Object,
    dest: &Path,
    apply: bool,
) -> Result<Outcome> {
    restore_from(cache, object, dest, apply)
}
