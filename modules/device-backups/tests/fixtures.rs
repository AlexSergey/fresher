//! The device-backups module on its fixture homes: what it must not claim or must leave out first, then what it holds
//! back and offers, and its golden report.
//!
//! `UPDATE_GOLDEN=1 cargo nextest run -p fresher-module-device-backups` rewrites `fixtures/golden/device-backups.json`;
//! the diff is reviewed: no decoy value, no phone number.

#[cfg(test)]
mod homes;
#[cfg(test)]
mod support;

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use fresher_core::{LeftOutItem, ReadError, SmallFiles, Text, TextArg, Timestamp};
use fresher_testing::{DiskFiles, FIXTURE_NOW, ModuleRun};

/// Where a home keeps its backups, relative to it.
const BACKUPS: &str = "Library/Application Support/MobileSync/Backup";

/// The values of `Info.plist` no report may show: the phone number, the IMEI and the serial number of the fixtures.
const DECOYS: [&str; 3] = ["+1 555 0142 7781", "350000000000017", "C0FFEE0TEST1"];

const DAY: u64 = 24 * 60 * 60;

/// The moment `days` days before the fixtures' now, plus `seconds`.
fn days_ago(days: u64, seconds: u64) -> Timestamp {
    Timestamp::from_secs(FIXTURE_NOW - days * DAY + seconds)
}

/// The folder of the backup `id` in the home at `root`.
fn backup(root: &Path, id: &str) -> PathBuf {
    root.join(BACKUPS).join(id)
}

/// The text argument `name` of `text`, when it is a text.
fn arg<'a>(text: &'a Text, name: &str) -> Option<&'a str> {
    match text.args().get(name) {
        Some(TextArg::Text(value)) => Some(value),
        _ => None,
    }
}

/// The run's left-out lines as (folder name, reason without the module's prefix).
fn left_out(run: &ModuleRun) -> Vec<(String, &str)> {
    let name =
        |item: &LeftOutItem| item.path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    run.left_out
        .iter()
        .map(|item| (name(item), item.reason.as_str().trim_start_matches("device-backups.left-out.")))
        .collect()
}

/// Reads the home's files from the disk and keeps every folder and name the module asked for.
#[derive(Debug, Default)]
struct Reads {
    asked: Mutex<Vec<(PathBuf, String)>>,
}

impl Reads {
    fn asked(&self) -> Vec<(PathBuf, String)> {
        self.asked.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

impl SmallFiles for Reads {
    fn head(&self, folder: &Path, name: &str, limit: usize) -> Result<Vec<u8>, ReadError> {
        self.asked.lock().unwrap_or_else(PoisonError::into_inner).push((folder.to_path_buf(), name.to_owned()));
        DiskFiles.head(folder, name, limit)
    }
}

mod negative {
    use std::collections::BTreeMap;
    use std::sync::Arc;

    use fresher_core::{ModuleOutcome, NewFinding, StoredSettings};
    use fresher_testing::{FIXTURE_NOW, Ports};

    use crate::homes::{HOMES, ports, run};
    use crate::{BACKUPS, DECOYS, Reads, arg, backup, left_out};

    #[test]
    fn nothing_in_the_not_claimed_home_is_claimed_or_left_out() {
        let (_tree, run) = run("not-claimed", &ports());

        assert_eq!(run.findings, Vec::<NewFinding>::new());
        assert_eq!(left_out(&run), []);
        assert_eq!(run.outcome, ModuleOutcome::Completed);
    }

    #[test]
    fn each_unreadable_description_is_one_cannot_tell_line_with_its_path_size_and_title() {
        let (tree, run) = run("left-out", &ports());

        let cannot_tell: Vec<&fresher_core::LeftOutItem> =
            run.left_out.iter().filter(|item| item.reason.as_str() == "device-backups.left-out.cannot-tell").collect();

        let ids: Vec<String> = ["a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8"].map(|pair| pair.repeat(20)).to_vec();
        assert_eq!(cannot_tell.len(), ids.len());
        for (item, id) in cannot_tell.iter().zip(&ids) {
            assert_eq!(item.path, backup(tree.root(), id), "{id}");
            assert!(item.sizes.logical.bytes() > 50_000_000, "{id}: {:?}", item.sizes);
            assert_eq!(item.category.as_str(), "device-backups.local-backups", "{id}");
            assert_eq!(item.title.key().as_str(), "device-backups.title-unknown", "{id}");
            assert_eq!(arg(&item.title, "id"), Some(id.as_str()), "{id}");
            assert_eq!(item.subject, None, "{id}");
        }
    }

    #[test]
    fn a_socket_the_systems_file_and_a_change_in_the_future_leave_a_backup_out() {
        let (_tree, run) = run("left-out", &ports());

        let others: Vec<(String, &str)> =
            left_out(&run).into_iter().filter(|(_, reason)| *reason != "cannot-tell").collect();
        assert_eq!(others, [("b1".repeat(20), "special"), ("b2".repeat(20), "not-yours"), ("b3".repeat(20), "recent")]);
        assert_eq!(run.findings, Vec::<NewFinding>::new());
    }

    #[test]
    fn a_backup_left_out_after_its_description_was_read_is_titled_by_the_device() {
        let (_tree, run) = run("left-out", &ports());

        let recent = run.left_out.iter().find(|item| item.reason.as_str().ends_with(".recent")).unwrap();

        assert_eq!(recent.title.key().as_str(), "device-backups.title");
        assert_eq!(arg(&recent.title, "device"), Some("Future iPhone"));
    }

    /// Only `Info.plist` is opened, only in a backup folder right in `Backup` that passed the rows needing no read;
    /// the description an `Info.plist` link points to is never read.
    #[test]
    fn only_the_info_plist_of_a_folder_that_passed_the_shape_is_read_and_a_link_is_never_followed() {
        let reads = Arc::new(Reads::default());
        let ports = Ports { files: Some(Arc::clone(&reads) as _), ..ports() };

        let (tree, run) = run("left-out", &ports);

        let asked = reads.asked();
        let read: Vec<(std::path::PathBuf, &str)> =
            asked.iter().map(|(folder, name)| (folder.clone(), name.as_str())).collect();
        let expected: Vec<(std::path::PathBuf, &str)> = ["a3", "a4", "a5", "a6", "a7", "a8", "b3"]
            .map(|pair| (backup(tree.root(), &pair.repeat(20)), "Info.plist"))
            .to_vec();
        assert_eq!(read, expected);
        assert!(asked.iter().all(|(folder, _)| folder.starts_with(tree.root().join(BACKUPS))));
        assert!(left_out(&run).contains(&("a8".repeat(20), "cannot-tell")));
    }

    #[test]
    fn no_finding_left_out_line_or_report_holds_a_decoy_value() {
        for home in HOMES {
            let (_tree, run) = run(home, &ports());

            let shown = format!("{:?}{:?}{}", run.findings, run.left_out, run.golden().unwrap());

            for decoy in DECOYS {
                assert!(!shown.contains(decoy), "{home} shows {decoy}");
            }
        }
    }

    #[test]
    fn a_setting_below_the_thirty_day_floor_still_holds_a_backup_thirteen_days_old() {
        let settings = StoredSettings { values: BTreeMap::from([("device-backups.older-than-days".into(), 7.into())]) };
        let ports = Ports { settings, ..Ports::at(FIXTURE_NOW + 10 * 86_400) };

        let (_tree, run) = run("held", &ports);

        assert_eq!(run.findings.len(), 1);
        assert_eq!(run.findings[0].hold(), Some(fresher_core::Hold::Recent));
    }
}

mod positive {
    use std::collections::BTreeMap;

    use fresher_core::{DangerLevel, Hold, Removal, StoredSettings, Subject, TextArg};
    use fresher_testing::{MatchOrder, Ports};

    use crate::homes::{HOMES, fixtures, ports, run};
    use crate::{arg, backup, days_ago, left_out};

    const IPHONE: &str = "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c";
    const IPAD: &str = "00008110-001A2B3C4D5E801E";
    const ARCHIVED: &str = "9a8b7c6d5e4f30211203f4e5d6c7b8a99a8b7c6d-20250301-101500";
    const ENCRYPTED: &str = "e1d2c3b4a5968778695a4b3c2d1e0f1a2b3c4d5e";

    #[test]
    fn a_backup_changed_three_days_ago_is_held_at_high() {
        let (tree, run) = run("held", &ports());

        assert_eq!(left_out(&run), []);
        assert_eq!(run.findings.len(), 1);
        let held = &run.findings[0];
        let folder = backup(tree.root(), "00008110-000C1D2E3F405162");
        assert_eq!(held.hold(), Some(Hold::Recent));
        assert_eq!(held.danger(), DangerLevel::High);
        assert_eq!(held.changed_after(), Some(days_ago(3, 0)));
        assert_eq!(held.reason().key().as_str(), "device-backups.reason");
        assert_eq!(arg(held.reason(), "model"), Some("iPhone 15"));
        assert_eq!(held.reason().args().get("date"), Some(&TextArg::Date(days_ago(3, 8 * 3600 + 30 * 60))));
        assert_eq!(arg(held.title(), "device"), Some("Fresh iPhone"));
        assert_eq!(held.removal(), &Removal::MoveToTrash(folder));
    }

    #[test]
    fn the_iphone_backup_is_offered_at_high_with_its_model_and_date() {
        let (tree, run) = run("offered", &ports());

        let iphone = run.findings.iter().find(|finding| finding.key().identity() == IPHONE).unwrap();

        let folder = backup(tree.root(), IPHONE);
        assert_eq!(iphone.hold(), None);
        assert_eq!(iphone.danger(), DangerLevel::High);
        assert_eq!(iphone.category().as_str(), "device-backups.local-backups");
        assert_eq!(iphone.title().key().as_str(), "device-backups.title");
        assert_eq!(arg(iphone.title(), "device"), Some("Test iPhone"));
        assert_eq!(iphone.reason().key().as_str(), "device-backups.reason");
        assert_eq!(arg(iphone.reason(), "model"), Some("iPhone 13"));
        assert_eq!(iphone.reason().args().get("date"), Some(&TextArg::Date(days_ago(40, 9 * 3600 + 15 * 60))));
        assert_eq!(iphone.subject(), &Subject::Path(folder.clone()));
        assert_eq!(iphone.removal(), &Removal::MoveToTrash(folder));
        assert_eq!(iphone.changed_after(), Some(days_ago(40, 0)));
        assert!(iphone.sizes().logical.bytes() > 50_000_000);
    }

    #[test]
    fn the_ipad_backup_with_only_its_device_name_and_type_is_offered() {
        let (_tree, run) = run("offered", &ports());

        let ipad = run.findings.iter().find(|finding| finding.key().identity() == IPAD).unwrap();

        assert_eq!(ipad.hold(), None);
        assert_eq!(arg(ipad.title(), "device"), Some("Test iPad"));
        assert_eq!(arg(ipad.reason(), "model"), Some("iPad13,1"));
    }

    #[test]
    fn the_archived_and_the_encrypted_backups_are_offered_like_the_others() {
        let (_tree, run) = run("offered", &ports());

        let mut offered: Vec<(&str, Option<&str>)> = run
            .findings
            .iter()
            .filter(|finding| finding.hold().is_none() && finding.danger() == DangerLevel::High)
            .map(|finding| (finding.key().identity(), arg(finding.title(), "device")))
            .collect();
        offered.sort_unstable();

        assert_eq!(
            offered,
            [
                (IPAD, Some("Test iPad")),
                (IPHONE, Some("Test iPhone")),
                (ARCHIVED, Some("Old Test iPhone")),
                (ENCRYPTED, Some("Encrypted Test iPhone")),
            ]
        );
        assert_eq!(left_out(&run), []);
    }

    #[test]
    fn the_setting_moves_the_days() {
        let settings =
            StoredSettings { values: BTreeMap::from([("device-backups.older-than-days".into(), 100.into())]) };
        let ports = Ports { settings, ..ports() };

        let (_tree, run) = run("offered", &ports);

        let mut held: Vec<&str> = run
            .findings
            .iter()
            .filter(|finding| finding.hold().is_some())
            .map(|finding| finding.key().identity())
            .collect();
        held.sort_unstable();
        assert_eq!(held, [IPAD, IPHONE, ENCRYPTED]);
        assert!(run.findings.iter().any(|finding| finding.key().identity() == ARCHIVED && finding.hold().is_none()));
    }

    #[test]
    fn the_answers_do_not_depend_on_the_order_of_the_matches() {
        let (_tree, walked) = run("offered", &ports());
        let (_tree, reversed) = run("offered", &Ports { order: MatchOrder::Reversed, ..ports() });

        assert_eq!(reversed.golden().unwrap(), walked.golden().unwrap());
    }

    /// The report of every home, by home.
    #[test]
    fn the_report_matches_the_golden_file() {
        let mut report = serde_json::Map::new();
        for home in HOMES {
            let (_tree, run) = run(home, &ports());
            report.insert(home.into(), serde_json::from_str(&run.golden().unwrap()).unwrap());
        }
        let report = serde_json::to_string_pretty(&report).unwrap() + "\n";
        let golden = fixtures().join("golden/device-backups.json");

        if std::env::var_os("UPDATE_GOLDEN").is_some() {
            std::fs::write(&golden, &report).unwrap();
        }
        assert_eq!(report, std::fs::read_to_string(&golden).unwrap());
    }
}
