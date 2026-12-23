//! How long one permanent delete of many small files takes, through the whole cleaner. No bar of its own: the time is
//! compared between two builds (plan 065: reading Stop and counting between two files may cost at most 5 %). Run by
//! hand, in release: `cargo nextest run -p fresher-cleaner --release --test delete_time --run-ignored only
//! --no-capture`.

mod positive {
    use std::fs;
    use std::os::unix::fs::MetadataExt as _;
    use std::sync::Arc;
    use std::time::Instant;

    use fresher_cleaner::{CleanerPorts, DiskCleaner, Reach};
    use fresher_core::{
        AccessStatus, ByteSize, CancelToken, CategoryDescriptor, CategoryId, Cleaner as _, CleanupContext, CleanupPlan,
        Confirmation, DangerLevel, Depth, Finding, FindingId, ItemOutcome, ModuleId, NewFinding, PlanId, PlanItem,
        Protection, Rehearsal, Removability, Removal, SANDBOX_MARKER, SANDBOX_SIGNATURE, ScanId, Sizes, Subject, Text,
        TextKey, Timestamp,
    };
    use fresher_testing::{FakeClock, FakeCommandRunner, FakeOpenFiles, FakeRunningApps, FakeTrash, FixedGroups};

    const FOLDERS: usize = 250;
    const FILES: usize = 200;

    #[test]
    #[ignore = "50,000 files, run by hand in release"]
    fn a_permanent_delete_of_fifty_thousand_files_is_measured() {
        let tree = tempfile::tempdir().unwrap();
        fs::write(tree.path().join(SANDBOX_MARKER), format!("{SANDBOX_SIGNATURE}\n")).unwrap();
        let cache = tree.path().join("cache");
        for folder in 0..FOLDERS {
            let folder = cache.join(format!("folder-{folder}"));
            fs::create_dir_all(&folder).unwrap();
            for file in 0..FILES {
                fs::write(folder.join(format!("file-{file}")), b"small").unwrap();
            }
        }

        let ports = CleanerPorts {
            trash: Arc::new(FakeTrash::new(tree.path().join(".Trash"))),
            open_files: Arc::new(FakeOpenFiles::default()),
            running: Arc::new(FakeRunningApps::default()),
            commands: Arc::new(FakeCommandRunner::default()),
            clock: Arc::new(FakeClock::at(1_000)),
            groups: Arc::new(FixedGroups(vec![])),
        };
        let user = fs::metadata(tree.path()).unwrap().uid();
        let none = Protection::default();
        let cleaner = DiskCleaner::new(Reach::Sandbox, user, tree.path().to_path_buf(), none.clone(), ports);
        let roots = vec![tree.path().to_path_buf()];
        let access = AccessStatus::default();
        let cx = CleanupContext { roots: &roots, protection: &none, access: &access, guarded: &[] };

        let category = CategoryId::new(ModuleId::new("demo").unwrap(), "demo.caches").unwrap();
        let text = |key: &str| Text::new(TextKey::new(key).unwrap());
        let finding = NewFinding::new(
            &CategoryDescriptor::new(category, DangerLevel::Low),
            "item".to_owned(),
            Subject::Path(cache.clone()),
            Sizes::complete(ByteSize::new(1 << 40), ByteSize::new(1 << 40)),
            text("t.title"),
            text("t.reason"),
            Removal::MoveToTrash(cache.clone()),
        );
        let item = PlanItem::new(&Finding::new(FindingId::new(1), finding, Removability::Removable));
        let rehearsed = cleaner.rehearse(&roots, std::slice::from_ref(&item), &cx, Depth::Quick);
        let Rehearsal::Passed(identity) = rehearsed[0] else { unreachable!("{rehearsed:?}") };
        let now = Timestamp::from_secs(1);
        let items = vec![item.with_identity(identity)];
        let plan = CleanupPlan::new(PlanId::new(1), now, ScanId::new(1), roots.clone(), items, vec![]).unwrap();
        let echo: Confirmation = serde_json::from_value(serde_json::json!({
            "plan": 1, "count": 1, "allocated": plan.summary().sizes.allocated,
            "highest": "low", "method": "permanent", "highRiskUnderstood": false,
        }))
        .unwrap();
        let plan = plan.confirm(&echo, now).unwrap();
        let mut outcomes = Vec::new();

        let started = Instant::now();
        cleaner.execute(plan, &cx, &CancelToken::new(), &|_| {}, &mut |done| outcomes.push(done.outcome));
        let elapsed = started.elapsed();

        eprintln!("a permanent delete of {} files: {} ms", FOLDERS * FILES, elapsed.as_millis());
        assert_eq!(outcomes, [ItemOutcome::Deleted]);
        assert!(!cache.exists());
    }
}
