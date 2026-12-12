use std::path::{Path, PathBuf};
use std::sync::Arc;

use fresher_core::{
    ByteSize, Completeness, DiskSpace, DiskState, Event, NodeKind, NotScanned, Sizes, StateId, Timestamp, VolumeFacts,
    VolumeId,
};
use fresher_testing::{FakeVolumes, FixedDiskState};

use super::Now;
use crate::testing::ScriptedWalk;

/// A scan that avoids nothing, without Full Disk Access.
const NOW: Now<'static> = Now { avoid: &[], all_files: false };

/// One huge file's size: the estimate never follows it.
fn sizes() -> Sizes {
    Sizes {
        logical: ByteSize::new(8_000_000_000_000),
        allocated: ByteSize::new(400),
        reclaimable: ByteSize::new(400),
        completeness: Completeness::Complete,
    }
}

/// A state of the given folders and of two files in each.
fn state_of(folders: &[&str]) -> FixedDiskState {
    let nodes = folders.iter().flat_map(|folder| {
        let folder = PathBuf::from(folder);
        let files = ["a", "b"].map(|name| (folder.join(name), NodeKind::File, sizes()));
        [(folder, NodeKind::Folder, sizes())].into_iter().chain(files)
    });
    FixedDiskState::new(StateId::new(1), Timestamp::from_secs(0), nodes)
}

/// A state whose only root is `root`, with two files.
fn state_at(root: &str) -> Arc<dyn DiskState> {
    Arc::new(state_of(&[root]))
}

/// A state of the fixture home, two files in it and two in its folder `Desktop`, which was not read for `reason`:
/// 5 entries.
fn closed(reason: NotScanned) -> FixedDiskState {
    state_of(&["/home", "/home/Desktop"]).with_not_scanned(Path::new("/home/Desktop"), reason)
}

/// The volume numbered `id`.
fn facts(id: u128) -> VolumeFacts {
    VolumeFacts { id: VolumeId::new(id), device: 1, case_sensitive: false, used: ByteSize::new(1) }
}

/// A volume that holds `entries` files and folders.
fn space(name: &str, entries: Option<u64>) -> DiskSpace {
    let space = FakeVolumes::disk(name, ByteSize::new(1000), ByteSize::new(700), ByteSize::new(300));
    DiskSpace { entries, ..space }
}

/// The start-up disk of 700 entries, holding the fixture home `/home`.
fn startup() -> FakeVolumes {
    FakeVolumes::default().with("/", facts(1)).with_space("/", space("Macintosh HD", Some(700)))
}

/// A walk of the fixture home with two progress steps that commits `states` in turn.
fn walk(states: Vec<Arc<dyn DiskState>>) -> ScriptedWalk {
    ScriptedWalk::new().progress(10, 100).progress(20, 200).committing(states)
}

/// The estimate of every `ScanProgress` in `events`, in order.
fn estimates(events: &[Event]) -> Vec<Option<u64>> {
    let progress = events.iter().filter_map(|event| match event {
        Event::ScanProgress { expected, .. } => Some(*expected),
        _ => None,
    });
    progress.collect()
}

mod negative {
    use std::path::PathBuf;

    use fresher_core::{NotScanned, Unreadable};
    use fresher_testing::FakeVolumes;

    use super::super::{Now, expected};
    use super::{NOW, closed, estimates, startup, state_at, walk};
    use crate::storage::roots::RootVolumes;
    use crate::testing::{Fixture, scan};

    #[test]
    fn a_first_scan_without_volumes_has_no_estimate() {
        let engine = Fixture::new(walk(Vec::new())).engine();

        let events = scan(&engine);

        assert_eq!(estimates(&events), [None, None]);
    }

    #[test]
    fn a_scan_of_other_roots_does_not_use_the_last_state() {
        let engine = Fixture::new(walk(vec![state_at("/Volumes/Work")])).volumes(startup()).engine();
        scan(&engine);

        let events = scan(&engine);

        assert_eq!(estimates(&events), [Some(700), Some(700)]);
    }

    #[test]
    fn a_volume_that_does_not_count_its_entries_leaves_the_estimate_unknown() {
        let roots = [PathBuf::from("/home"), PathBuf::from("/Volumes/Work")];
        let port =
            startup().with("/Volumes/Work", super::facts(2)).with_space("/Volumes/Work", super::space("W", None));
        let volumes = RootVolumes::read(Some(&port), None, &roots);

        assert_eq!(expected(None, &roots, &volumes, &NOW), None);
    }

    #[test]
    fn a_volume_without_its_facts_leaves_the_estimate_unknown() {
        let roots = [PathBuf::from("/home"), PathBuf::from("/Volumes/Work")];
        let port = FakeVolumes::default()
            .with("/", super::facts(1))
            .with_space("/home", super::space("Macintosh HD", Some(700)))
            .with("/Volumes/Work", super::facts(2));
        let volumes = RootVolumes::read(Some(&port), None, &roots);

        assert_eq!(expected(None, &roots, &volumes, &NOW), None);
    }

    #[test]
    fn no_roots_have_no_estimate() {
        let state = state_at("/home");

        assert_eq!(expected(Some(&*state), &[], &RootVolumes::default(), &NOW), None);
    }

    #[test]
    fn a_last_state_without_a_place_now_open_is_not_enough() {
        let roots = [PathBuf::from("/home")];
        let volumes = RootVolumes::read(Some(&startup()), None, &roots);

        assert_eq!(expected(Some(&closed(NotScanned::Avoided)), &roots, &volumes, &NOW), Some(700));

        let guarded = closed(NotScanned::Unreadable(Unreadable::Guarded));
        assert_eq!(expected(Some(&guarded), &roots, &volumes, &Now { all_files: true, ..NOW }), Some(700));
    }
}

mod positive {
    use std::path::PathBuf;

    use fresher_core::{NotScanned, Unreadable};

    use super::super::{Now, expected};
    use super::{NOW, closed, estimates, startup, state_at, state_of, walk};
    use crate::storage::roots::RootVolumes;
    use crate::testing::{Fixture, scan};

    #[test]
    fn a_second_scan_estimates_by_the_last_states_entries() {
        let engine = Fixture::new(walk(vec![state_at("/home")])).volumes(startup()).engine();
        scan(&engine);

        let events = scan(&engine);

        assert_eq!(estimates(&events), [Some(2), Some(2)]);
    }

    #[test]
    fn a_first_scan_estimates_by_the_volumes_entries() {
        let engine = Fixture::new(walk(Vec::new())).volumes(startup()).engine();

        let events = scan(&engine);

        assert_eq!(estimates(&events), [Some(700), Some(700)]);
    }

    #[test]
    fn a_root_inside_another_is_counted_through_it() {
        let state = state_at("/home");
        let roots = [PathBuf::from("/home"), PathBuf::from("/home/Projects"), PathBuf::from("/home")];

        assert_eq!(expected(Some(&*state), &roots, &RootVolumes::default(), &NOW), Some(2));
    }

    #[test]
    fn the_places_outside_the_roots_count_too() {
        let state = state_of(&["/home", "/private/tmp"]);

        assert_eq!(expected(Some(&state), &[PathBuf::from("/home")], &RootVolumes::default(), &NOW), Some(4));
    }

    #[test]
    fn a_place_still_closed_keeps_the_last_states_estimate() {
        let roots = [PathBuf::from("/home")];
        let volumes = RootVolumes::read(Some(&startup()), None, &roots);
        let avoid = [PathBuf::from("/home/Desktop")];

        let avoided = expected(Some(&closed(NotScanned::Avoided)), &roots, &volumes, &Now { avoid: &avoid, ..NOW });
        let guarded = expected(Some(&closed(NotScanned::Unreadable(Unreadable::Guarded))), &roots, &volumes, &NOW);

        assert_eq!((avoided, guarded), (Some(5), Some(5)));
    }

    #[test]
    fn two_volumes_add_up_their_entries() {
        let roots = [PathBuf::from("/home"), PathBuf::from("/Volumes/Work")];
        let work = super::space("Work", Some(250));
        let volumes = startup().with("/Volumes/Work", super::facts(2)).with_space("/Volumes/Work", work);

        let estimate = expected(None, &roots, &RootVolumes::read(Some(&volumes), None, &roots), &NOW);

        assert_eq!(estimate, Some(950));
    }
}
