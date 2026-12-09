//! The system's holders (plan 061): the swap in use and a macOS update waiting to be installed, read from what the
//! system says without root at the end of a scan the user started, and described as `Holder` insights of the core.

use fresher_core::{ByteSize, DiskSpace, Insight, SystemError, SystemHolder};

/// The least swap in use that is a holder: less is not worth a restart.
pub(crate) const SWAP_FLOOR: ByteSize = ByteSize::new(1 << 30);

/// The least an `Update` volume holds when an update waits in it: without one it holds a few megabytes.
pub(crate) const UPDATE_FLOOR: ByteSize = ByteSize::new(1 << 30);

/// The name of the start-up disk's neighbour where macOS keeps a downloaded update.
const UPDATE_VOLUME: &str = "Update";

/// The holders of `swap`, the swap in use as the system answered, and of `boot`, the start-up disk's space, in that
/// order: each only at or above its floor. A swap that cannot be read and a disk without its space are no holder.
pub(crate) fn system_holders(swap: Result<ByteSize, SystemError>, boot: Option<&DiskSpace>) -> Vec<Insight> {
    let swap = swap.ok().filter(|used| *used >= SWAP_FLOOR).map(|used| SystemHolder::Swap.insight(used));
    let update = boot
        .and_then(|space| space.neighbours.iter().find(|next| next.name == UPDATE_VOLUME))
        .map(|update| update.used)
        .filter(|used| *used >= UPDATE_FLOOR)
        .map(|used| SystemHolder::PendingUpdate.insight(used));
    swap.into_iter().chain(update).collect()
}

#[cfg(test)]
#[path = "holders_tests.rs"]
mod tests;
