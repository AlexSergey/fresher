//! Clearing the scan cache (plan 062): the user's press on Advanced. Nothing is deleted; the cache's files are
//! emptied, and the results in memory stay.

use fresher_core::{CommandError, WalkError};

use crate::Engine;
use crate::error::lock;

impl Engine {
    /// Empties the walk's cache, so the next scan reads every folder (`NoCache`). Refused `Busy` while a scan or a
    /// cleanup runs, with nothing cleared: the machine's lock is held until the cache is empty, so no scan starts
    /// meanwhile. A cache that cannot be emptied is `Storage`, logged with its kind. The findings, the totals and the
    /// state in memory are untouched: what is on screen is still true.
    pub fn clear_scan_cache(&self) -> Result<(), CommandError> {
        let machine = lock(&self.shared.machine)?;
        machine.idle()?;
        let result = self.shared.ports.walk.clear_cache().map_err(|error| {
            if let WalkError::ClearCache { kind } = &error {
                tracing::warn!(kind = %kind, "the scan cache could not be cleared");
            } else {
                tracing::warn!(%error, "the scan cache could not be cleared");
            }
            CommandError::Storage
        });
        drop(machine);
        result
    }
}

#[cfg(test)]
#[path = "clear_cache_tests.rs"]
mod tests;
