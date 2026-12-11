//! The marker and the log file on temporary data folders.

use std::fs;

use fresher_core::StoreError;
use tempfile::TempDir;

use super::{FileSessionLog, FileSessionMarker, LastSession};
use crate::DataFolder;

fn folder() -> (TempDir, DataFolder) {
    let root = TempDir::new().unwrap();
    let folder = DataFolder::open(root.path()).unwrap();
    (root, folder)
}

mod negative {
    use std::os::unix::fs::symlink;

    use super::*;

    #[test]
    fn a_broken_marker_is_ended_and_is_written_over() {
        let (root, folder) = folder();
        fs::write(root.path().join("session.json"), b"{ not json").unwrap();

        let (_marker, last) = FileSessionMarker::begin(&folder).unwrap();

        assert_eq!(last, LastSession::Ended);
        assert!(fs::read_to_string(root.path().join("session.json")).unwrap().contains("\"running\""));
    }

    #[test]
    fn an_empty_marker_is_ended() {
        let (root, folder) = folder();
        fs::write(root.path().join("session.json"), b"").unwrap();

        assert_eq!(FileSessionMarker::begin(&folder).unwrap().1, LastSession::Ended);
    }

    #[test]
    fn a_marker_of_a_newer_version_is_ended_and_is_written_over() {
        let (root, folder) = folder();
        fs::write(
            root.path().join("session.json"),
            br#"{ "format": "session", "version": 2, "state": "running", "log": true }"#,
        )
        .unwrap();

        let (_marker, last) = FileSessionMarker::begin(&folder).unwrap();

        assert_eq!(last, LastSession::Ended);
        assert!(fs::read_to_string(root.path().join("session.json")).unwrap().contains("\"version\": 1"));
    }

    #[test]
    fn a_marker_of_another_format_is_ended() {
        let (root, folder) = folder();
        fs::write(
            root.path().join("session.json"),
            br#"{ "format": "settings", "version": 1, "state": "running", "log": true }"#,
        )
        .unwrap();

        assert_eq!(FileSessionMarker::begin(&folder).unwrap().1, LastSession::Ended);
    }

    #[test]
    fn the_marker_holds_no_path() {
        let (root, folder) = folder();
        let (marker, _) = FileSessionMarker::begin(&folder).unwrap();
        marker.set_log(true).unwrap();

        let text = fs::read_to_string(root.path().join("session.json")).unwrap();

        assert!(!text.contains(root.path().to_str().unwrap()), "{text}");
        assert!(!text.contains('/'), "{text}");
    }

    #[test]
    fn the_log_stops_at_its_cap_with_one_last_line() {
        let (_root, folder) = folder();
        let log = FileSessionLog::start(&folder, 20).unwrap();

        for number in 0..10 {
            log.append(&format!("line {number}"));
        }

        assert_eq!(FileSessionLog::read_last(&folder, 100).unwrap(), ["line 0", "line 1", "the log reached its limit"]);
    }

    #[test]
    fn reading_the_last_lines_of_no_file_is_empty() {
        let (_root, folder) = folder();

        assert_eq!(FileSessionLog::read_last(&folder, 10), Ok(Vec::new()));
    }

    #[test]
    fn a_log_that_is_a_link_is_refused_to_start_and_to_read() {
        let (root, folder) = folder();
        let target = root.path().join("elsewhere.txt");
        fs::write(&target, b"secret\n").unwrap();
        symlink(&target, root.path().join("session.log")).unwrap();
        let refused = Err(StoreError::Io { kind: std::io::ErrorKind::InvalidInput });

        assert_eq!(FileSessionLog::start(&folder, 100).map(|_| ()), refused);
        assert_eq!(FileSessionLog::read_last(&folder, 10), refused.map(|()| Vec::new()));
        assert_eq!(fs::read_to_string(&target).unwrap(), "secret\n");
    }
}

mod positive {
    use std::os::unix::fs::PermissionsExt;
    use std::sync::Arc;
    use std::thread;

    use super::*;

    #[test]
    fn begin_on_a_new_folder_is_first() {
        let (_root, folder) = folder();

        assert_eq!(FileSessionMarker::begin(&folder).unwrap().1, LastSession::First);
    }

    #[test]
    fn begin_then_end_then_begin_is_ended() {
        let (_root, folder) = folder();
        let (marker, _) = FileSessionMarker::begin(&folder).unwrap();
        marker.end().unwrap();

        assert_eq!(FileSessionMarker::begin(&folder).unwrap().1, LastSession::Ended);
    }

    #[test]
    fn begin_then_begin_without_end_is_running_without_a_log() {
        let (_root, folder) = folder();
        FileSessionMarker::begin(&folder).unwrap();

        assert_eq!(FileSessionMarker::begin(&folder).unwrap().1, LastSession::Running { recorded_log: false });
    }

    #[test]
    fn a_session_that_recorded_a_log_and_did_not_end_says_so() {
        let (_root, folder) = folder();
        let (marker, _) = FileSessionMarker::begin(&folder).unwrap();
        marker.set_log(true).unwrap();

        assert_eq!(FileSessionMarker::begin(&folder).unwrap().1, LastSession::Running { recorded_log: true });
    }

    #[test]
    fn a_session_that_recorded_a_log_and_ended_is_ended() {
        let (_root, folder) = folder();
        let (marker, _) = FileSessionMarker::begin(&folder).unwrap();
        marker.set_log(true).unwrap();
        marker.end().unwrap();

        assert_eq!(FileSessionMarker::begin(&folder).unwrap().1, LastSession::Ended);
    }

    #[test]
    fn the_marker_names_its_format_and_version() {
        let (root, folder) = folder();
        FileSessionMarker::begin(&folder).unwrap();

        let value: serde_json::Value =
            serde_json::from_slice(&fs::read(root.path().join("session.json")).unwrap()).unwrap();

        assert_eq!(value["format"], "session");
        assert_eq!(value["version"], 1);
        assert_eq!(value["state"], "running");
        assert_eq!(value["log"], false);
    }

    #[test]
    fn a_second_start_keeps_the_first_file_as_the_previous_log() {
        let (root, folder) = folder();
        let first = FileSessionLog::start(&folder, 1000).unwrap();
        first.append("first session");

        let second = FileSessionLog::start(&folder, 1000).unwrap();
        second.append("second session");

        assert_eq!(fs::read_to_string(root.path().join("session.previous.log")).unwrap(), "first session\n");
        assert_eq!(FileSessionLog::read_last(&folder, 10).unwrap(), ["second session"]);
    }

    #[test]
    fn the_log_file_is_private_to_the_user() {
        let (root, folder) = folder();
        FileSessionLog::start(&folder, 1000).unwrap();

        let mode = fs::metadata(root.path().join("session.log")).unwrap().permissions().mode();

        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    fn read_last_answers_the_last_lines_in_order() {
        let (_root, folder) = folder();
        let log = FileSessionLog::start(&folder, 1000).unwrap();
        for number in 1..=5 {
            log.append(&format!("line {number}"));
        }

        assert_eq!(FileSessionLog::read_last(&folder, 3).unwrap(), ["line 3", "line 4", "line 5"]);
        assert_eq!(FileSessionLog::read_last(&folder, 99).unwrap().len(), 5);
    }

    #[test]
    fn a_line_with_a_newline_stays_one_line() {
        let (_root, folder) = folder();
        let log = FileSessionLog::start(&folder, 1000).unwrap();

        log.append("one\ntwo");

        assert_eq!(FileSessionLog::read_last(&folder, 10).unwrap(), ["one two"]);
    }

    #[test]
    fn appends_from_many_threads_are_whole_lines() {
        let (_root, folder) = folder();
        let log = Arc::new(FileSessionLog::start(&folder, 100_000).unwrap());

        let handles: Vec<_> = (0..4)
            .map(|thread_number| {
                let log = Arc::clone(&log);
                thread::spawn(move || {
                    for number in 0..50 {
                        log.append(&format!("thread {thread_number} line {number}"));
                    }
                })
            })
            .collect();
        for handle in handles {
            handle.join().unwrap();
        }

        let lines = FileSessionLog::read_last(&folder, 1000).unwrap();
        assert_eq!(lines.len(), 200);
        assert!(lines.iter().all(|line| line.starts_with("thread ") && line.contains(" line ")));
    }

    #[test]
    fn read_last_starts_at_a_whole_line_when_the_file_is_over_the_cap() {
        let (root, folder) = folder();
        let line = "x".repeat(99);
        let count = usize::try_from(super::super::SESSION_LOG_CAP).unwrap() / 100 + 50;
        fs::write(root.path().join("session.log"), format!("{line}\n").repeat(count)).unwrap();

        let lines = FileSessionLog::read_last(&folder, usize::MAX).unwrap();

        assert!(lines.len() < count);
        assert!(lines.iter().all(|read| *read == line));
    }
}
