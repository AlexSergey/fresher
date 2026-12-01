//! The Mac's other accounts end to end: the app-leftovers home `fixtures/homes/app-leftovers-flow.toml` with the real
//! scanner, settings file, journal and `DiskCleaner`, on a volume whose used space is well above the home's tree. With
//! other accounts, the storage map names them among the reasons of the home volume's remainder; without, it names
//! none.

#[cfg(test)]
#[expect(dead_code, reason = "the other accounts' flows compare no golden file")]
mod support;

#[cfg(test)]
#[path = "app_leftovers_home/mod.rs"]
#[expect(dead_code, reason = "the app-leftovers home is shared; these flows scan it only")]
mod flow;

#[cfg(test)]
mod checks {
    use fresher_core::{ByteSize, PartKind, RemainderReason, StorageMap};
    use fresher_testing::{FakeAccounts, FakeVolumes};

    use crate::flow::home_engine::{Extras, engine_with};
    use crate::flow::{Flow, Setup, parts};

    /// The home, its engine on a 500 GB volume with 200 GB used and the other accounts `accounts`, scanned once.
    pub(crate) fn scanned(accounts: FakeAccounts) -> Flow {
        let mut flow = Flow::new();
        let gb = |count: u64| ByteSize::new(count * 1_000_000_000);
        let extras = Extras {
            space: Some(FakeVolumes::disk("Macintosh HD", gb(500), gb(200), gb(250))),
            accounts: std::sync::Arc::new(accounts),
            ..Extras::default()
        };
        flow.engine =
            engine_with(&flow.sandbox, &flow.stated, &flow.open_files, parts(&flow.sandbox, Setup::default()), extras);
        flow.scan();
        flow
    }

    /// The reasons of the remainder of the map's only volume, with the remainder's allocated bytes.
    pub(crate) fn remainder(map: &StorageMap) -> (Vec<RemainderReason>, u64) {
        map.volumes[0]
            .parts()
            .iter()
            .find_map(|part| match &part.kind {
                PartKind::Remainder { reasons, .. } => Some((reasons.clone(), part.sizes.allocated.bytes())),
                _ => None,
            })
            .unwrap()
    }
}

mod negative {
    use fresher_core::RemainderReason;
    use fresher_testing::FakeAccounts;

    use crate::checks::{remainder, scanned};

    #[test]
    fn a_mac_with_no_other_account_has_no_line() {
        let flow = scanned(FakeAccounts::default());

        let (reasons, bytes) = remainder(&flow.engine.storage_map().unwrap());

        assert!(bytes >= 1_000_000_000, "{bytes}");
        assert_eq!(reasons, [RemainderReason::SnapshotsAndBookkeeping, RemainderReason::ChangedDuringScan]);
    }
}

mod positive {
    use fresher_core::RemainderReason;
    use fresher_testing::FakeAccounts;

    use crate::checks::{remainder, scanned};

    #[test]
    fn a_scanned_home_names_the_two_other_accounts() {
        // The port's contract: the names come sorted.
        let flow = scanned(FakeAccounts::new(vec!["admin".to_owned(), "anna".to_owned()]));

        let (reasons, _) = remainder(&flow.engine.storage_map().unwrap());

        assert_eq!(
            reasons,
            [
                RemainderReason::OtherAccounts { names: vec!["admin".to_owned(), "anna".to_owned()] },
                RemainderReason::SnapshotsAndBookkeeping,
                RemainderReason::ChangedDuringScan,
            ]
        );
    }
}
