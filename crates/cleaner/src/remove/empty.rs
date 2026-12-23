//! An emptied folder: each of its entries goes on its own, checked again beneath the verified folder; the folder
//! stays.

use fresher_core::{Act, EntryKind, Failure, ItemOutcome, PermanentConsent, SkipReason, Trash};

use crate::beneath::{self, entries};
use crate::guard::{self, Verified};
use crate::paths::open_failure;
use crate::remove::{Course, Removed, delete_entry, to_trash};

/// Where the entries of a removal of several go: an emptied folder's, or the parts of an item of several paths.
#[derive(Clone, Copy)]
pub(crate) enum Way<'a> {
    Trash(&'a dyn Trash),
    Permanent(&'a PermanentConsent),
}

impl Way<'_> {
    /// The end of a removal of several that Stop ended after `gone` went: parts in the Trash, or entries deleted at
    /// any depth.
    pub(crate) const fn stopped(self, gone: u64) -> ItemOutcome {
        match (gone, self) {
            (0, _) => ItemOutcome::NotReached,
            (gone, Self::Trash(_)) => ItemOutcome::PartlyMoved { gone },
            (gone, Self::Permanent(_)) => ItemOutcome::PartlyDeleted { gone },
        }
    }
}

/// Empties the verified folder: its place must still hold it, then its entries are listed from its held handle and
/// each is checked against the identity the listing gave right before it goes — moved to the Trash (opened beneath
/// the folder through no link, checks 5 to 7) or deleted beneath the held handle. `Emptied { moved, skipped }` counts
/// the entries that went and those that did not. Stop is read before each entry, and inside one that is deleted: with
/// entries left it ends `NotReached` when nothing went, else `PartlyMoved` or `PartlyDeleted`, never `Emptied`; when
/// nothing went but the Trash call moved something else in an entry's place, it ends with that failure. What went to
/// the Trash is returned for the journal.
pub(crate) fn empty(folder: Verified, act: Act<'_>, way: Way<'_>, course: Course<'_>) -> Removed {
    if let Err(reason) = in_place(&folder) {
        return Removed::ended(ItemOutcome::Skipped { reason });
    }
    let Ok(entries) = entries(folder.handle().file()) else {
        return Removed::ended(ItemOutcome::Skipped { reason: SkipReason::CheckFailed });
    };
    if matches!(way, Way::Trash(_)) {
        // Each entry moves whole, whatever it holds; a delete counts at any depth, as its caller told the tally.
        course.tally.expect(u64::try_from(entries.len()).unwrap_or(u64::MAX));
    }
    let elsewhere = ItemOutcome::Failed { reason: Failure::LandedElsewhere.text() };
    let (mut moved, mut skipped) = (0_u32, 0_u32);
    let mut trashed = Vec::new();
    let before = course.tally.gone();
    let mut stopped = false;
    // The Trash call moved something else in an entry's place: not counted, but not nothing either.
    let mut landed_elsewhere = false;
    for entry in entries {
        if course.cancel.is_cancelled() {
            stopped = true;
            break;
        }
        let Some(listed) = entry.identity else {
            skipped = skipped.saturating_add(1);
            continue;
        };
        let removed = match way {
            Way::Trash(trash) => match guard::verify_entry(&folder, &entry.name, listed) {
                Ok(entry) => to_trash(entry, act, trash),
                Err(reason) => Removed::ended(ItemOutcome::Skipped { reason }),
            },
            Way::Permanent(consent) => delete_entry(&folder, &entry.name, listed, act, consent, course),
        };
        trashed.extend(removed.trashed);
        match removed.outcome {
            ItemOutcome::Moved => {
                moved = moved.saturating_add(1);
                course.tally.one();
            }
            // The delete counted its own entries.
            ItemOutcome::Deleted => moved = moved.saturating_add(1),
            ItemOutcome::NotReached | ItemOutcome::PartlyDeleted { .. } => {
                stopped = true;
                break;
            }
            outcome => {
                skipped = skipped.saturating_add(1);
                landed_elsewhere |= outcome == elsewhere;
            }
        }
    }
    drop(folder);
    let outcome = match (stopped, course.tally.gone().saturating_sub(before)) {
        (true, 0) if landed_elsewhere => elsewhere,
        (true, gone) => way.stopped(gone),
        (false, _) => ItemOutcome::Emptied { moved, skipped },
    };
    Removed { outcome, trashed, status: None, went: None }
}

/// The folder's place, its parent opened through no link, still holds the verified folder; a link there is
/// `ThroughLink`, anything else `Replaced`.
fn in_place(folder: &Verified) -> Result<(), SkipReason> {
    let physical = &folder.placed().physical;
    let (Some(parent), Some(name)) = (physical.parent(), physical.file_name()) else {
        return Err(SkipReason::CheckFailed);
    };
    let parent = beneath::open_folder(parent).map_err(|error| open_failure(&error))?;
    let found = beneath::identity_at(&parent, name).map_err(|error| open_failure(&error))?;
    if found == folder.identity() {
        Ok(())
    } else if found.kind() == EntryKind::Symlink {
        Err(SkipReason::ThroughLink)
    } else {
        Err(SkipReason::Replaced)
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};
    use std::os::unix::fs::symlink;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};

    use fresher_core::{CancelToken, Landed, Trash, TrashError};
    use fresher_testing::FakeTrash;

    use crate::test_support::Meddling;

    /// A Trash that swaps `entry` for a link to `target` on its first move.
    fn swapping(trash: PathBuf, entry: PathBuf, target: PathBuf) -> Meddling {
        Meddling::new(Arc::new(FakeTrash::new(trash)), move || {
            fs::rename(&entry, entry.with_extension("away")).unwrap();
            symlink(&target, &entry).unwrap();
        })
    }

    /// A Trash that cancels the cleanup on its first move.
    fn cancelling(trash: PathBuf, cancel: CancelToken) -> Meddling {
        Meddling::new(Arc::new(FakeTrash::new(trash)), move || cancel.cancel())
    }

    /// A Trash whose first call moves `decoy` instead of the entry; it cancels the cleanup on its call `last`.
    struct Decoying {
        inner: FakeTrash,
        decoy: PathBuf,
        last: u32,
        cancel: CancelToken,
        calls: Mutex<u32>,
    }

    impl Trash for Decoying {
        fn move_to_trash(&self, path: &Path, held: &File) -> Result<Landed, TrashError> {
            let call = {
                let mut calls = self.calls.lock().unwrap();
                *calls += 1;
                *calls
            };
            if call == self.last {
                self.cancel.cancel();
            }
            if call > 1 {
                return self.inner.move_to_trash(path, held);
            }
            let landed = self.decoy.with_extension("landed");
            fs::rename(&self.decoy, &landed).unwrap();
            Ok(Landed { at: path.to_path_buf(), reported: Some(landed) })
        }

        fn put_back(&self, landed: &Path, original: &Path) -> Result<(), TrashError> {
            self.inner.put_back(landed, original)
        }
    }

    mod negative {
        use std::fs;
        use std::sync::{Arc, Mutex};

        use fresher_core::{CancelToken, Failure, ItemOutcome, Method, SkipReason};
        use fresher_testing::FakeTrash;

        use super::{Decoying, cancelling, swapping};
        use crate::remove::{Removed, Way, empty};
        use crate::test_support::{Flags, Meddling, Setup, Stops, confirmed, listing, verified};

        fn setup() -> Setup {
            Setup::new(
                r#"
                [[file]]
                path = "home/cache/a.bin"
                [[file]]
                path = "home/cache/b.bin"
                [[file]]
                path = "home/cache/c.bin"
                [[file]]
                path = "outside/keep.txt"
                "#,
            )
        }

        #[test]
        fn an_emptied_folder_skips_an_entry_swapped_for_a_link() {
            let setup = setup();
            let plan = confirmed(&setup, &[], Method::Trash);
            let trash = swapping(setup.at(".Trash"), setup.physical("home/cache/b.bin"), setup.at("outside/keep.txt"));

            let removed =
                empty(verified(&setup, "home/cache"), plan.act(), Way::Trash(&trash), Stops::never().course());

            assert_eq!(removed.outcome, ItemOutcome::Emptied { moved: 2, skipped: 1 });
            assert!(fs::symlink_metadata(setup.at("home/cache/b.bin")).unwrap().file_type().is_symlink());
            assert!(setup.at("outside/keep.txt").exists());
            assert_eq!(removed.trashed.len(), 2);
        }

        #[test]
        fn a_folder_swapped_for_a_link_after_the_check_is_not_emptied_for_good() {
            let setup = setup();
            let plan = confirmed(&setup, &[], Method::Permanent);
            let folder = verified(&setup, "home/cache");
            fs::rename(setup.at("home/cache"), setup.at("home/away")).unwrap();
            std::os::unix::fs::symlink(setup.at("outside"), setup.at("home/cache")).unwrap();

            let removed = empty(folder, plan.act(), Way::Permanent(plan.permanent().unwrap()), Stops::never().course());

            assert_eq!(removed.outcome, ItemOutcome::Skipped { reason: SkipReason::ThroughLink });
            assert!(setup.at("outside/keep.txt").exists());
            assert_eq!(fs::read_dir(setup.at("home/away")).unwrap().count(), 3);
        }

        #[test]
        fn an_entry_the_system_refuses_to_delete_is_skipped_and_the_others_go() {
            let setup = setup();
            let plan = confirmed(&setup, &[], Method::Permanent);
            let _flags = Flags::lock(&setup.at("home/cache/b.bin"));

            let removed = empty(
                verified(&setup, "home/cache"),
                plan.act(),
                Way::Permanent(plan.permanent().unwrap()),
                Stops::never().course(),
            );

            assert_eq!(removed.outcome, ItemOutcome::Emptied { moved: 2, skipped: 1 });
            assert!(setup.at("home/cache/b.bin").exists());
            assert!(!setup.at("home/cache/a.bin").exists() && !setup.at("home/cache/c.bin").exists());
        }

        #[test]
        fn a_stop_before_the_emptying_reaches_nothing_either_way() {
            for method in [Method::Trash, Method::Permanent] {
                let setup = setup();
                let before = listing(setup.tree.root());
                let plan = confirmed(&setup, &[], method);
                let trash = FakeTrash::new(setup.at(".Trash"));
                let way = plan.permanent().map_or(Way::Trash(&trash), Way::Permanent);

                let removed = empty(verified(&setup, "home/cache"), plan.act(), way, Stops::before().course());

                assert_eq!(removed, Removed::ended(ItemOutcome::NotReached), "{method:?}");
                assert_eq!(listing(setup.tree.root()), before, "{method:?}");
            }
        }

        #[test]
        fn a_stop_inside_a_folder_of_the_emptied_one_counts_every_entry_that_went() {
            let setup = setup();
            for name in ["one", "two", "three"] {
                fs::create_dir_all(setup.at("home/cache/b/deep")).unwrap();
                fs::write(setup.at("home/cache/b/deep").join(name), b"x").unwrap();
            }
            let plan = confirmed(&setup, &[], Method::Permanent);
            // `a.bin` whole, then `b/deep/one` and `b/deep/three`.
            let stops = Stops::at(3);

            let removed = empty(
                verified(&setup, "home/cache"),
                plan.act(),
                Way::Permanent(plan.permanent().unwrap()),
                stops.course(),
            );

            assert_eq!(removed, Removed::ended(ItemOutcome::PartlyDeleted { gone: 3 }));
            let left: Vec<_> = listing(&setup.at("home/cache")).into_iter().map(|entry| entry.0).collect();
            assert_eq!(left, ["b", "b/deep", "b/deep/two", "b.bin", "c.bin"].map(std::path::PathBuf::from));
        }

        #[test]
        fn a_stop_after_an_entry_refused_part_way_counts_what_went_of_it() {
            let setup = setup();
            fs::create_dir(setup.at("home/cache/a")).unwrap();
            fs::write(setup.at("home/cache/a/one"), b"x").unwrap();
            fs::write(setup.at("home/cache/a/two"), b"x").unwrap();
            let _flags = Flags::lock(&setup.at("home/cache/a/two"));
            let plan = confirmed(&setup, &[], Method::Permanent);

            // `a/one` goes and `a/two` is refused, then `a.bin` goes.
            let removed = empty(
                verified(&setup, "home/cache"),
                plan.act(),
                Way::Permanent(plan.permanent().unwrap()),
                Stops::at(2).course(),
            );

            assert_eq!(removed.outcome, ItemOutcome::PartlyDeleted { gone: 2 });
            assert!(setup.at("home/cache/a/two").exists() && setup.at("home/cache/b.bin").exists());
        }

        #[test]
        fn a_stop_after_only_refused_entries_reaches_nothing() {
            let setup = setup();
            let before = listing(setup.tree.root());
            let plan = confirmed(&setup, &[], Method::Trash);
            let cancel = CancelToken::new();
            let inner = FakeTrash::new(setup.at(".Trash")).refusing(setup.physical("home/cache/a.bin"));
            let trash = Meddling::new(Arc::new(inner), {
                let cancel = cancel.clone();
                move || cancel.cancel()
            });

            let removed =
                empty(verified(&setup, "home/cache"), plan.act(), Way::Trash(&trash), Stops::by(&cancel).course());

            assert_eq!(removed, Removed::ended(ItemOutcome::NotReached));
            assert_eq!(listing(setup.tree.root()), before);
        }

        #[test]
        fn a_stop_after_a_decoy_moved_in_place_of_an_entry_never_says_nothing_was_done() {
            let elsewhere = ItemOutcome::Failed { reason: Failure::LandedElsewhere.text() };
            // The stop comes with the decoy's move, then only after the next entry went.
            for (last, outcome) in [(1, elsewhere), (2, ItemOutcome::PartlyMoved { gone: 1 })] {
                let setup = setup();
                let plan = confirmed(&setup, &[], Method::Trash);
                let cancel = CancelToken::new();
                let trash = Decoying {
                    inner: FakeTrash::new(setup.at(".Trash")),
                    decoy: setup.at("outside/keep.txt"),
                    last,
                    cancel: cancel.clone(),
                    calls: Mutex::new(0),
                };

                let removed =
                    empty(verified(&setup, "home/cache"), plan.act(), Way::Trash(&trash), Stops::by(&cancel).course());

                assert_eq!(removed.outcome, outcome);
                assert_eq!(removed.trashed.len(), trash.inner.moved().len(), "the decoy is not journalled");
                assert!(setup.at("home/cache/a.bin").exists() && setup.at("home/cache/c.bin").exists());
            }
        }

        #[test]
        fn an_emptied_folder_stops_between_entries_when_cancelled() {
            let setup = setup();
            let plan = confirmed(&setup, &[], Method::Trash);
            let cancel = CancelToken::new();
            let trash = cancelling(setup.at(".Trash"), cancel.clone());

            let removed =
                empty(verified(&setup, "home/cache"), plan.act(), Way::Trash(&trash), Stops::by(&cancel).course());

            assert_eq!(removed.outcome, ItemOutcome::PartlyMoved { gone: 1 });
            assert_eq!(removed.trashed.len(), 1);
            assert!(!setup.at("home/cache/a.bin").exists());
            assert!(setup.at("home/cache/b.bin").exists() && setup.at("home/cache/c.bin").exists());
        }

        #[test]
        fn an_entry_without_a_trash_is_skipped() {
            let setup = setup();
            let plan = confirmed(&setup, &[], Method::Trash);
            let trash = FakeTrash::new(setup.at(".Trash")).without_trash();

            let removed =
                empty(verified(&setup, "home/cache"), plan.act(), Way::Trash(&trash), Stops::never().course());

            assert_eq!(removed.outcome, ItemOutcome::Emptied { moved: 0, skipped: 3 });
            assert_eq!(removed.trashed, Vec::new());
        }

        #[test]
        fn a_folder_that_is_gone_is_not_emptied() {
            let setup = setup();
            let plan = confirmed(&setup, &[], Method::Trash);
            let folder = verified(&setup, "home/cache");
            fs::rename(setup.at("home/cache"), setup.at("moved")).unwrap();
            let trash = FakeTrash::new(setup.at(".Trash"));

            let removed = empty(folder, plan.act(), Way::Trash(&trash), Stops::never().course());

            assert!(matches!(removed.outcome, ItemOutcome::Skipped { .. }));
            assert_eq!(trash.moved(), Vec::<std::path::PathBuf>::new());
        }
    }

    mod positive {
        use fresher_core::{ItemOutcome, Method};
        use fresher_testing::FakeTrash;

        use crate::remove::{Way, empty};
        use crate::test_support::{Setup, Stops, confirmed, verified};

        fn setup() -> Setup {
            Setup::new(
                r#"
                [[file]]
                path = "home/cache/a.bin"
                [[file]]
                path = "home/cache/inner/b.bin"
                [[symlink]]
                path = "home/cache/link"
                target = "../../outside"
                [[file]]
                path = "outside/keep.txt"
                "#,
            )
        }

        #[test]
        fn an_emptied_folder_stays_and_its_entries_go() {
            let setup = setup();
            let plan = confirmed(&setup, &[], Method::Trash);
            let trash = FakeTrash::new(setup.at(".Trash"));

            let removed =
                empty(verified(&setup, "home/cache"), plan.act(), Way::Trash(&trash), Stops::never().course());

            assert_eq!(removed.outcome, ItemOutcome::Emptied { moved: 3, skipped: 0 });
            assert!(setup.at("home/cache").is_dir());
            assert_eq!(std::fs::read_dir(setup.at("home/cache")).unwrap().count(), 0);
            let originals: Vec<_> = removed.trashed.iter().map(|item| item.original.clone()).collect();
            assert_eq!(
                originals,
                [setup.at("home/cache/a.bin"), setup.at("home/cache/inner"), setup.at("home/cache/link")]
            );
            assert!(setup.at("outside/keep.txt").exists());
        }

        #[test]
        fn a_stop_after_the_last_entry_is_a_whole_emptying_either_way() {
            for (method, last) in [(Method::Trash, 3), (Method::Permanent, 4)] {
                let setup = setup();
                let plan = confirmed(&setup, &[], method);
                let trash = FakeTrash::new(setup.at(".Trash"));
                let way = plan.permanent().map_or(Way::Trash(&trash), Way::Permanent);
                let stops = Stops::at(last);

                let removed = empty(verified(&setup, "home/cache"), plan.act(), way, stops.course());

                assert_eq!(removed.outcome, ItemOutcome::Emptied { moved: 3, skipped: 0 }, "{method:?}");
                assert!(stops.course().cancel.is_cancelled(), "the stop came: {method:?}");
                assert_eq!(std::fs::read_dir(setup.at("home/cache")).unwrap().count(), 0);
            }
        }

        #[test]
        fn an_emptied_folder_can_be_emptied_for_good() {
            let setup = setup();
            let plan = confirmed(&setup, &[], Method::Permanent);
            let consent = plan.permanent().unwrap();

            let removed =
                empty(verified(&setup, "home/cache"), plan.act(), Way::Permanent(consent), Stops::never().course());

            assert_eq!(removed.outcome, ItemOutcome::Emptied { moved: 3, skipped: 0 });
            assert_eq!(removed.trashed, Vec::new());
            assert!(setup.at("home/cache").is_dir());
            assert!(setup.at("outside/keep.txt").exists());
        }
    }
}
