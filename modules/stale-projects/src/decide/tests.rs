//! The decision tables, one test per row, keep before offer; then the properties.

use fresher_core::{Artifact, ByteSize, Completeness, LastChange, Sizes, Timestamp};

use crate::decide::Scan;

const DAY: u64 = 24 * 60 * 60;
const NOW: u64 = 1_767_225_600;

/// A time `days` days before the scan.
fn ago(days: u64) -> Timestamp {
    Timestamp::from_secs(NOW - days * DAY)
}

/// A scan now, with the default 365 days.
fn scan() -> Scan {
    Scan { now: Timestamp::from_secs(NOW), days: 365 }
}

/// A folder of 100 bytes, read in full, last changed as `last_change` says.
fn folder(last_change: LastChange) -> Artifact {
    let size = ByteSize::new(100);
    Artifact {
        path: "/home/Code/app/target".into(),
        sizes: Sizes::complete(size, size),
        last_change,
        newest_file: None,
    }
}

fn partial(folder: Artifact) -> Artifact {
    Artifact { sizes: Sizes { completeness: Completeness::Partial, ..folder.sizes }, ..folder }
}

mod negative {
    use fresher_core::{Completeness, LastChange, Sizes, Timestamp};

    use super::{NOW, ago, folder, partial, scan};
    use crate::decide::{Reason, Staleness, Verdict, artifact, cache, group_activity, staleness};

    fn held(reason: Reason, newest: Timestamp) -> Verdict {
        Verdict::Held { reason, newest }
    }

    #[test]
    fn a_recent_item_of_unknown_time_stays_left_out() {
        let future = Timestamp::from_secs(NOW + 10 * super::DAY);
        let active = staleness(LastChange::Known(future), &scan());
        let stale = Staleness::Stale { since: ago(800) };

        assert_eq!(active, Staleness::Active { last: future });
        assert_eq!(
            artifact(&folder(LastChange::Known(ago(800))), true, active, &scan()),
            Verdict::LeftOut(Reason::Recent)
        );
        let ahead = folder(LastChange::Known(future));
        assert_eq!(artifact(&ahead, true, stale, &scan()), Verdict::LeftOut(Reason::Recent));
        assert_eq!(
            artifact(&ahead, true, Staleness::Active { last: ago(3) }, &scan()),
            Verdict::LeftOut(Reason::Recent)
        );
        assert_eq!(cache(&ahead, true, &scan()), Verdict::LeftOut(Reason::CacheRecent));
    }

    #[test]
    fn a_held_folder_holding_a_file_of_a_future_time_stays_left_out() {
        let future = Some(Timestamp::from_secs(NOW + super::DAY));
        let ahead = fresher_core::Artifact { newest_file: future, ..folder(LastChange::Known(ago(3))) };

        let active = Staleness::Active { last: ago(3) };
        assert_eq!(artifact(&ahead, true, active, &scan()), Verdict::LeftOut(Reason::Recent));
        assert_eq!(cache(&ahead, true, &scan()), Verdict::LeftOut(Reason::CacheRecent));
    }

    #[test]
    fn a_recent_item_that_fails_a_later_row_gets_that_rows_reason() {
        let active = Staleness::Active { last: ago(3) };
        let stale = Staleness::Stale { since: ago(800) };
        let unread = Verdict::LeftOut(Reason::Unread);

        for activity in [LastChange::AtLeast(ago(3)), LastChange::AtLeast(Timestamp::from_secs(NOW + super::DAY))] {
            assert_eq!(staleness(activity, &scan()), Staleness::Unread, "a group not read in full: {activity:?}");
        }
        assert_eq!(artifact(&partial(folder(LastChange::Known(ago(800)))), true, active, &scan()), unread);
        assert_eq!(artifact(&folder(LastChange::AtLeast(ago(800))), true, active, &scan()), unread);
        assert_eq!(artifact(&folder(LastChange::Unknown), true, active, &scan()), unread);
        assert_eq!(artifact(&partial(folder(LastChange::Known(ago(3)))), true, stale, &scan()), unread);
        assert_eq!(artifact(&folder(LastChange::AtLeast(ago(3))), true, stale, &scan()), unread);
        assert_eq!(cache(&partial(folder(LastChange::Known(ago(3)))), true, &scan()), unread);
        assert_eq!(cache(&folder(LastChange::AtLeast(ago(3))), true, &scan()), unread);
    }

    #[test]
    fn an_unread_project_older_than_the_days_keeps_its_artifacts() {
        let activity = LastChange::AtLeast(ago(800));

        let group = staleness(activity, &scan());

        assert_eq!(group, Staleness::Unread);
        assert_eq!(artifact(&folder(activity), true, group, &scan()), Verdict::LeftOut(Reason::Unread));
    }

    #[test]
    fn an_unknown_activity_keeps_its_artifacts() {
        let group = staleness(LastChange::Unknown, &scan());

        assert_eq!(group, Staleness::Unread);
        assert_eq!(artifact(&folder(LastChange::Unknown), true, group, &scan()), Verdict::LeftOut(Reason::Unread));
    }

    #[test]
    fn an_artifact_read_in_part_is_kept_unread() {
        let group = Staleness::Stale { since: ago(800) };
        let old = folder(LastChange::Known(ago(800)));
        let unknown = Sizes { completeness: Completeness::Unknown, ..old.sizes };

        assert_eq!(artifact(&partial(old.clone()), true, group, &scan()), Verdict::LeftOut(Reason::Unread));
        let unknown = fresher_core::Artifact { sizes: unknown, ..old };
        assert_eq!(artifact(&unknown, true, group, &scan()), Verdict::LeftOut(Reason::Unread));
    }

    #[test]
    fn an_artifact_changed_within_the_days_is_held_back_even_in_a_stale_project() {
        let group = Staleness::Stale { since: ago(800) };

        for time in [ago(0), ago(7), ago(364)] {
            assert_eq!(
                artifact(&folder(LastChange::Known(time)), true, group, &scan()),
                held(Reason::Recent, time),
                "{time:?}"
            );
        }
    }

    #[test]
    fn an_artifact_of_an_active_project_is_held_by_the_newer_of_its_own_and_its_projects_time() {
        let active = Staleness::Active { last: ago(30) };

        assert_eq!(artifact(&folder(LastChange::Known(ago(3))), true, active, &scan()), held(Reason::Recent, ago(3)));
        assert_eq!(
            artifact(&folder(LastChange::Known(ago(800))), true, active, &scan()),
            held(Reason::Recent, ago(30))
        );
    }

    #[test]
    fn an_artifact_of_a_stale_project_not_dated_in_full_is_kept_unread() {
        let group = Staleness::Stale { since: ago(800) };

        for last_change in [LastChange::Unknown, LastChange::AtLeast(ago(800))] {
            assert_eq!(
                artifact(&folder(last_change), true, group, &scan()),
                Verdict::LeftOut(Reason::Unread),
                "{last_change:?}"
            );
        }
    }

    #[test]
    fn an_artifact_the_module_did_not_match_is_not_claimed() {
        for group in [Staleness::Active { last: ago(3) }, Staleness::Unread, Staleness::Stale { since: ago(800) }] {
            assert_eq!(artifact(&folder(LastChange::Known(ago(800))), false, group, &scan()), Verdict::NotClaimed);
        }
    }

    #[test]
    fn a_cache_the_module_did_not_match_is_not_claimed() {
        assert_eq!(cache(&folder(LastChange::Known(ago(800))), false, &scan()), Verdict::NotClaimed);
    }

    #[test]
    fn a_cache_built_within_seven_days_is_held_back() {
        for time in [ago(0), ago(6)] {
            assert_eq!(cache(&folder(LastChange::Known(time)), true, &scan()), held(Reason::CacheRecent, time));
        }
    }

    #[test]
    fn a_cache_read_in_part_is_kept_unread() {
        let old = partial(folder(LastChange::Known(ago(30))));

        assert_eq!(cache(&old, true, &scan()), Verdict::LeftOut(Reason::Unread));
    }

    #[test]
    fn an_unknown_or_old_at_least_cache_is_kept_unread() {
        for last_change in [LastChange::Unknown, LastChange::AtLeast(ago(7)), LastChange::AtLeast(ago(30))] {
            assert_eq!(cache(&folder(last_change), true, &scan()), Verdict::LeftOut(Reason::Unread), "{last_change:?}");
        }
    }

    #[test]
    fn a_member_that_cannot_be_dated_keeps_its_group_from_being_stale() {
        let unread = [
            group_activity([LastChange::Known(ago(800)), LastChange::Unknown]),
            group_activity([LastChange::Known(ago(800)), LastChange::AtLeast(ago(900))]),
            group_activity([]),
        ];

        for activity in unread {
            assert_eq!(staleness(activity, &scan()), Staleness::Unread, "{activity:?}");
        }
    }

    #[test]
    fn a_nested_member_changed_lately_keeps_its_group_active() {
        let members = [LastChange::Known(ago(800)), LastChange::Known(ago(3))];
        let undated = [LastChange::Known(ago(800)), LastChange::Known(ago(3)), LastChange::Unknown];

        assert_eq!(staleness(group_activity(members), &scan()), Staleness::Active { last: ago(3) });
        assert_eq!(staleness(group_activity(undated), &scan()), Staleness::Unread, "not read in full comes first");
    }
}

mod positive {
    use fresher_core::{Artifact, ByteSize, Completeness, LastChange, Sizes, Timestamp};

    use super::{ago, folder, scan};
    use crate::decide::{Reason, Staleness, Verdict, artifact, cache, group_activity, less, staleness};

    fn held(reason: Reason, newest: Timestamp) -> Verdict {
        Verdict::Held { reason, newest }
    }

    #[test]
    fn a_project_changed_within_the_days_is_active_and_holds_its_artifacts_back() {
        for time in [ago(364), ago(0)] {
            let group = staleness(LastChange::Known(time), &scan());

            assert_eq!(group, Staleness::Active { last: time });
            let old = folder(LastChange::Known(ago(800)));
            assert_eq!(artifact(&old, true, group, &scan()), held(Reason::Recent, time), "{time:?}");
        }
    }

    #[test]
    fn a_file_inside_a_held_folder_newer_than_its_folders_bounds_it() {
        let rewritten = Artifact { newest_file: Some(ago(1)), ..folder(LastChange::Known(ago(800))) };
        let cache_rewritten = Artifact { newest_file: Some(ago(1)), ..folder(LastChange::Known(ago(3))) };
        let older_file = Artifact { newest_file: Some(ago(900)), ..folder(LastChange::Known(ago(3))) };

        let active = Staleness::Active { last: ago(30) };
        assert_eq!(artifact(&rewritten, true, active, &scan()), held(Reason::Recent, ago(1)));
        assert_eq!(cache(&cache_rewritten, true, &scan()), held(Reason::CacheRecent, ago(1)));
        assert_eq!(cache(&older_file, true, &scan()), held(Reason::CacheRecent, ago(3)), "a file older bounds nothing");
    }

    #[test]
    fn a_file_time_never_turns_an_offer_into_a_hold() {
        let stale = Staleness::Stale { since: ago(800) };
        let rewritten = Artifact { newest_file: Some(ago(1)), ..folder(LastChange::Known(ago(800))) };

        assert_eq!(artifact(&rewritten, true, stale, &scan()), Verdict::Offered);
        assert_eq!(
            cache(&Artifact { newest_file: Some(ago(1)), ..folder(LastChange::Known(ago(30))) }, true, &scan()),
            Verdict::Offered
        );
    }

    #[test]
    fn an_artifact_of_a_stale_project_is_offered() {
        let activity = LastChange::Known(ago(365));

        let group = staleness(activity, &scan());

        assert_eq!(group, Staleness::Stale { since: ago(365) });
        assert_eq!(artifact(&folder(LastChange::Known(ago(365))), true, group, &scan()), Verdict::Offered);
    }

    #[test]
    fn a_cache_unused_for_seven_days_is_offered_whatever_the_project_s_age() {
        for last_change in [LastChange::Known(ago(7)), LastChange::Known(ago(800))] {
            assert_eq!(cache(&folder(last_change), true, &scan()), Verdict::Offered, "{last_change:?}");
        }
    }

    #[test]
    fn less_never_goes_below_zero_and_keeps_the_completeness() {
        let sizes = Sizes {
            logical: ByteSize::new(100),
            allocated: ByteSize::new(80),
            reclaimable: ByteSize::new(60),
            completeness: Completeness::Partial,
        };
        let parts = [Sizes::new(ByteSize::new(30), ByteSize::new(50), ByteSize::new(70)), Sizes::ZERO];

        let left = less(sizes, &parts);

        assert_eq!(
            left,
            Sizes {
                logical: ByteSize::new(70),
                allocated: ByteSize::new(30),
                reclaimable: ByteSize::ZERO,
                completeness: Completeness::Partial,
            }
        );
        assert_eq!(less(sizes, &[]), sizes);
    }

    #[test]
    fn a_group_is_stale_since_its_newest_member() {
        let members = [LastChange::Known(ago(900)), LastChange::Known(ago(400)), LastChange::Known(ago(800))];

        assert_eq!(staleness(group_activity(members), &scan()), Staleness::Stale { since: ago(400) });
    }

    mod properties {
        use fresher_core::{LastChange, Timestamp};
        use proptest::prelude::*;

        use super::super::{DAY, NOW, ago, folder, scan};
        use crate::decide::{Scan, Verdict, artifact, cache, group_activity, staleness};

        fn activity() -> impl Strategy<Value = LastChange> {
            let time = (0..800 * DAY).prop_map(|ago| Timestamp::from_secs(NOW - ago));
            prop_oneof![
                Just(LastChange::Unknown),
                time.clone().prop_map(LastChange::Known),
                time.prop_map(LastChange::AtLeast),
            ]
        }

        /// The same kind of change, `later` seconds after.
        fn moved(activity: LastChange, later: u64) -> LastChange {
            let move_on = |time: Timestamp| Timestamp::from_secs(time.secs() + later);
            match activity {
                LastChange::Known(time) => LastChange::Known(move_on(time)),
                LastChange::AtLeast(time) => LastChange::AtLeast(move_on(time)),
                LastChange::Unknown => LastChange::Unknown,
            }
        }

        fn offered(verdict: Verdict) -> bool {
            verdict == Verdict::Offered
        }

        proptest! {
            #[test]
            fn a_later_activity_never_turns_a_keep_into_an_offer(
                first in activity(), second in activity(), later in 0..800 * DAY, days in 30..3650u32,
            ) {
                let scan = Scan { days, ..scan() };
                let artifact_of = |members: [LastChange; 2]| {
                    artifact(&folder(LastChange::Known(ago(800))), true, staleness(group_activity(members), &scan), &scan)
                };

                if !offered(artifact_of([first, second])) {
                    prop_assert!(!offered(artifact_of([moved(first, later), second])));
                    prop_assert!(!offered(artifact_of([first, moved(second, later)])));
                }
            }

            #[test]
            fn a_later_artifact_change_never_turns_a_keep_into_an_offer(
                last_change in activity(), later in 0..800 * DAY, days in 30..3650u32,
            ) {
                let scan = Scan { days, ..scan() };
                let group = staleness(LastChange::Known(ago(3650)), &scan);

                if !offered(artifact(&folder(last_change), true, group, &scan)) {
                    prop_assert!(!offered(artifact(&folder(moved(last_change, later)), true, group, &scan)));
                }
            }

            #[test]
            fn an_item_is_held_exactly_when_the_same_item_older_is_offered(
                first in activity(), second in activity(), own in activity(), complete in any::<bool>(),
                days in 30..3650u32,
            ) {
                let scan = Scan { days, ..scan() };
                let back = |activity: LastChange, by: u32| match activity {
                    LastChange::Known(time) => LastChange::Known(Timestamp::from_secs(time.secs() - u64::from(by) * DAY)),
                    LastChange::AtLeast(time) => LastChange::AtLeast(Timestamp::from_secs(time.secs() - u64::from(by) * DAY)),
                    LastChange::Unknown => LastChange::Unknown,
                };
                let sized = |last_change: LastChange| {
                    let item = folder(last_change);
                    if complete { item } else { fresher_core::Artifact { sizes: fresher_core::Sizes { completeness: fresher_core::Completeness::Partial, ..item.sizes }, ..item } }
                };
                let now = artifact(&sized(own), true, staleness(group_activity([first, second]), &scan), &scan);
                let older = artifact(&sized(back(own, days)), true, staleness(group_activity([back(first, days), back(second, days)]), &scan), &scan);
                let cache_now = cache(&sized(own), true, &scan);
                let cache_older = cache(&sized(back(own, crate::CACHE_UNUSED_DAYS)), true, &scan);

                for (now, older) in [(now, older), (cache_now, cache_older)] {
                    prop_assert_eq!(matches!(now, Verdict::Held { .. } | Verdict::Offered), offered(older), "{:?} then {:?}", now, older);
                }
            }

            #[test]
            fn a_later_cache_change_never_turns_a_keep_into_an_offer(
                last_change in activity(), later in 0..800 * DAY,
            ) {
                if !offered(cache(&folder(last_change), true, &scan())) {
                    prop_assert!(!offered(cache(&folder(moved(last_change, later)), true, &scan())));
                }
            }
        }
    }
}
