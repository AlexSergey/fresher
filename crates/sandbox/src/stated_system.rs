use std::fmt;
use std::path::Path;
use std::sync::Arc;

use fresher_core::{ByteSize, DiskSpace, Neighbour, NeighbourRole, ReadError, VolumeFacts, Volumes};
use fresher_testing::FakeSwap;
use serde::{Deserialize, Serialize};

/// The name of the start-up disk's neighbour where macOS keeps a downloaded update, as the system names it.
const UPDATE_VOLUME: &str = "Update";

/// What a sandbox's Mac holds outside its files, as a case file's `[system]` header states it, in bytes: the swap in
/// use and the size of a macOS update waiting in the start-up disk's `Update` volume. Sandbox mode answers these and
/// never the Mac's: a sandbox that states neither has no swap it can read and no waiting update.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StatedSystem {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    swap: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    update: Option<u64>,
}

impl StatedSystem {
    /// The swap in use the header states.
    pub const fn swap(&self) -> Option<u64> {
        self.swap
    }

    /// The size of the waiting update the header states.
    pub const fn update(&self) -> Option<u64> {
        self.update
    }

    /// Whether it states nothing.
    pub(crate) const fn is_empty(&self) -> bool {
        self.swap.is_none() && self.update.is_none()
    }

    /// The swap sandbox mode reads: the stated one, else a swap that cannot be read.
    pub fn swap_usage(&self) -> FakeSwap {
        self.swap.map_or_else(FakeSwap::unknown, |used| FakeSwap::used(ByteSize::new(used)))
    }

    /// The identities of the core's holders the header expects, in the order the core describes them: `swap`, then
    /// `pending-update`, each when stated.
    pub fn holders(&self) -> Vec<&'static str> {
        let swap = self.swap.map(|_| "swap");
        let update = self.update.map(|_| "pending-update");
        swap.into_iter().chain(update).collect()
    }
}

/// The volumes of sandbox mode with the start-up disk's `Update` neighbour the sandbox states: every `Update` the inner
/// volumes answer is dropped, and the stated one, if any, added, so a sandbox never shows the Mac's own waiting update.
pub struct StatedUpdate {
    inner: Arc<dyn Volumes>,
    update: Option<ByteSize>,
}

impl StatedUpdate {
    /// `inner` with the waiting update `system` states, or none.
    pub fn new(inner: Arc<dyn Volumes>, system: StatedSystem) -> Self {
        Self { inner, update: system.update.map(ByteSize::new) }
    }
}

impl fmt::Debug for StatedUpdate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("StatedUpdate").field("update", &self.update).finish_non_exhaustive()
    }
}

impl Volumes for StatedUpdate {
    fn identify(&self, path: &Path) -> Result<VolumeFacts, ReadError> {
        self.inner.identify(path)
    }

    fn available(&self, path: &Path) -> Result<ByteSize, ReadError> {
        self.inner.available(path)
    }

    fn space(&self, path: &Path) -> Result<DiskSpace, ReadError> {
        let mut space = self.inner.space(path)?;
        space.neighbours.retain(|next| next.name != UPDATE_VOLUME);
        if let Some(used) = self.update {
            space.neighbours.push(Neighbour { name: UPDATE_VOLUME.to_owned(), role: NeighbourRole::System, used });
        }
        Ok(space)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use fresher_core::{ByteSize, Neighbour, NeighbourRole, Volumes as _};
    use fresher_testing::FakeVolumes;

    use super::{StatedSystem, StatedUpdate};

    /// A Mac's volume whose `Update` neighbour holds `update` bytes, beside the system's.
    fn mac(update: u64) -> Arc<FakeVolumes> {
        let mut disk = FakeVolumes::disk("Macintosh HD", ByteSize::new(1000), ByteSize::new(600), ByteSize::new(400));
        let neighbour = |name: &str, used: u64| Neighbour {
            name: name.to_owned(),
            role: NeighbourRole::System,
            used: ByteSize::new(used),
        };
        disk.neighbours = vec![neighbour("macOS", 100), neighbour("Update", update)];
        Arc::new(FakeVolumes::default().with_space("/", disk))
    }

    fn system(text: &str) -> StatedSystem {
        toml::from_str(text).unwrap()
    }

    /// The `Update` neighbours `volumes` answers for `/`.
    fn updates(volumes: &StatedUpdate) -> Vec<ByteSize> {
        let space = volumes.space(Path::new("/")).unwrap();
        space.neighbours.iter().filter(|next| next.name == "Update").map(|next| next.used).collect()
    }

    mod negative {
        use fresher_core::{ByteSize, SwapUsage as _};

        use super::{StatedSystem, StatedUpdate, mac, system, updates};

        #[test]
        fn an_unknown_key_is_refused() {
            assert!(toml::from_str::<StatedSystem>("memory = 1").is_err());
        }

        #[test]
        fn a_sandbox_that_states_no_update_hides_the_macs_own() {
            let volumes = StatedUpdate::new(mac(5 << 30), StatedSystem::default());

            assert_eq!(updates(&volumes), Vec::<ByteSize>::new());
        }

        #[test]
        fn a_sandbox_that_states_no_swap_reads_none() {
            let empty = StatedSystem::default();

            assert!(empty.swap_usage().used().is_err());
            assert_eq!(empty.holders(), Vec::<&str>::new());
            assert!(empty.is_empty());
            assert!(!system("swap = 1").is_empty());
        }
    }

    mod positive {
        use std::path::Path;

        use fresher_core::{ByteSize, SwapUsage as _, Volumes as _};

        use super::{StatedUpdate, mac, system, updates};

        #[test]
        fn the_stated_update_replaces_the_macs_and_keeps_the_other_neighbours() {
            let volumes = StatedUpdate::new(mac(5 << 30), system("update = 3221225472"));

            assert_eq!(updates(&volumes), [ByteSize::new(3_221_225_472)]);
            let space = volumes.space(Path::new("/")).unwrap();
            assert_eq!(space.neighbours[0].name, "macOS");
            assert_eq!((space.capacity, space.used), (ByteSize::new(1000), ByteSize::new(600)));
        }

        #[test]
        fn the_stated_swap_is_read_and_both_holders_are_expected_in_order() {
            let stated = system("swap = 2147483648\nupdate = 3221225472");

            assert_eq!(stated.swap_usage().used(), Ok(ByteSize::new(2_147_483_648)));
            assert_eq!(stated.holders(), ["swap", "pending-update"]);
            assert_eq!((stated.swap(), stated.update()), (Some(2_147_483_648), Some(3_221_225_472)));
        }
    }
}
