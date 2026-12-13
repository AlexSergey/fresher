use std::fmt;
use std::path::Path;
use std::sync::Arc;

use fresher_core::{ByteSize, DiskSpace, Neighbour, NeighbourRole, ReadError, VolumeFacts, Volumes};
use fresher_testing::FakeVolumes;

use crate::DemoVolume;

/// The name of macOS's own system volume, as the Finder's disk utility shows it.
const MACOS_VOLUME: &str = "macOS";

/// The files and folders a stated volume says it holds, far more than any demo world has: the engine estimates a first
/// scan by them, so a demo's bar measures against them (`PacedWalk`).
pub const STATED_ENTRIES: u64 = 1_000_000;

/// The volumes of sandbox mode in a demo world that states its volume: the stated space answered for every path, so
/// the app never shows the developer's disk; which volume a path is on and the bytes still available are the inner
/// volumes'.
pub struct StatedSpace {
    inner: Arc<dyn Volumes>,
    space: DiskSpace,
}

impl StatedSpace {
    /// `inner` with the space of `volume`: a plain internal volume mounted at `/`, no purgeable space, and macOS's
    /// system volume as its one neighbour when the world states its size.
    pub fn new(inner: Arc<dyn Volumes>, volume: &DemoVolume) -> Self {
        let bytes = ByteSize::new;
        let mut space =
            FakeVolumes::disk(volume.name(), bytes(volume.capacity()), bytes(volume.used()), bytes(volume.free()));
        space.entries = Some(STATED_ENTRIES);
        if volume.macos() > 0 {
            let used = bytes(volume.macos());
            space.neighbours.push(Neighbour { name: MACOS_VOLUME.to_owned(), role: NeighbourRole::System, used });
        }
        Self { inner, space }
    }
}

impl fmt::Debug for StatedSpace {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("StatedSpace").field("space", &self.space).finish_non_exhaustive()
    }
}

impl Volumes for StatedSpace {
    fn identify(&self, path: &Path) -> Result<VolumeFacts, ReadError> {
        self.inner.identify(path)
    }

    fn available(&self, path: &Path) -> Result<ByteSize, ReadError> {
        self.inner.available(path)
    }

    fn space(&self, _path: &Path) -> Result<DiskSpace, ReadError> {
        Ok(self.space.clone())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use fresher_core::{ByteSize, VolumeFacts, VolumeId};
    use fresher_testing::FakeVolumes;

    use super::StatedSpace;
    use crate::{CaseFile, DemoVolume};

    /// The volume a demo world states: 1000 bytes, 600 used, 400 free.
    fn volume() -> DemoVolume {
        let text = "feature = \"developer-mac\"\n[demo]\nnow = 1795000000\nshows = [\"trial.caches\"]\n\
                    [demo.volume]\nname = \"Macintosh HD\"\ncapacity = 1000\nused = 600\nfree = 400\n\
                    [[case]]\nname = \"a cache\"\nkind = \"scenery\"\n[[case.file]]\npath = \"home/a.bin\"\n";
        CaseFile::parse(text).unwrap().demo().unwrap().volume().unwrap().clone()
    }

    fn facts() -> VolumeFacts {
        VolumeFacts { id: VolumeId::new(7), device: 16, case_sensitive: false, used: ByteSize::new(1 << 30) }
    }

    fn inner() -> Arc<FakeVolumes> {
        Arc::new(FakeVolumes::default().with("/box", facts()).answering_available(Ok(ByteSize::new(123))))
    }

    mod negative {
        use std::path::Path;
        use std::sync::Arc;

        use fresher_core::{ReadError, Volumes as _};
        use fresher_testing::FakeVolumes;

        use super::{StatedSpace, inner, volume};

        #[test]
        fn the_inner_volumes_space_is_never_asked() {
            let inner = inner();
            let stated = StatedSpace::new(Arc::<FakeVolumes>::clone(&inner), &volume());

            assert!(stated.space(Path::new("/elsewhere")).is_ok());
            assert_eq!(inner.space_calls(), 0);
        }

        #[test]
        fn a_path_the_inner_volumes_do_not_know_is_not_identified() {
            let stated = StatedSpace::new(inner(), &volume());

            assert_eq!(stated.identify(Path::new("/elsewhere")), Err(ReadError::Vanished));
        }
    }

    mod positive {
        use std::path::Path;

        use fresher_core::{ByteSize, MountKind, NeighbourRole, Volumes as _};

        use super::{StatedSpace, facts, inner, volume};
        use crate::STATED_ENTRIES;

        #[test]
        fn the_stated_space_is_answered_for_any_path() {
            let stated = StatedSpace::new(inner(), &volume());

            for path in ["/", "/box/home", "/Volumes/External"] {
                let space = stated.space(Path::new(path)).unwrap();

                assert_eq!(space.name, "Macintosh HD", "{path}");
                assert_eq!(
                    (space.capacity, space.used, space.free),
                    (ByteSize::new(1000), ByteSize::new(600), ByteSize::new(400))
                );
                assert_eq!((space.mount_point.as_path(), space.kind), (Path::new("/"), MountKind::Internal));
                assert_eq!((space.purgeable, space.neighbours.len()), (None, 0));
                assert_eq!(space.entries, Some(STATED_ENTRIES), "a scan with no entries to expect shows no progress");
            }
        }

        #[test]
        fn a_stated_macos_size_is_the_system_volume_beside_it() {
            let text = "feature = \"developer-mac\"\n[demo]\nnow = 1795000000\nshows = [\"trial.caches\"]\n\
                        [demo.volume]\nname = \"Macintosh HD\"\ncapacity = 1000\nused = 500\nfree = 300\nmacos = 150\n\
                        [[case]]\nname = \"a cache\"\nkind = \"scenery\"\n[[case.file]]\npath = \"home/a.bin\"\n";
            let volume = crate::CaseFile::parse(text).unwrap().demo().unwrap().volume().unwrap().clone();

            let space = StatedSpace::new(inner(), &volume).space(Path::new("/")).unwrap();

            let neighbours: Vec<_> =
                space.neighbours.iter().map(|next| (next.name.as_str(), next.role, next.used)).collect();
            assert_eq!(neighbours, [("macOS", NeighbourRole::System, ByteSize::new(150))]);
        }

        #[test]
        fn identify_and_available_are_the_inner_volumes() {
            let stated = StatedSpace::new(inner(), &volume());

            assert_eq!(stated.identify(Path::new("/box/home")), Ok(facts()));
            assert_eq!(stated.available(Path::new("/box/home")), Ok(ByteSize::new(123)));
        }
    }
}
