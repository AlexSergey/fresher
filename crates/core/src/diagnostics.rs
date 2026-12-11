//! The IPC types of diagnostics: what the last scan read and how long each of its phases took.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{AccessStatus, FailureKind, FullScanReason, LastScan, ModuleId, Text, TextKey, Timestamp};

/// What one scan read and how long each phase took, on the engine's clock.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ScanStats {
    /// Entries the walk read; 0 for a walk that did not end.
    #[ts(type = "number")]
    pub entries: u64,
    /// Folders that could not be read, every reason summed.
    #[ts(type = "number")]
    pub unreadable: u64,
    /// Folders not entered on purpose (other volumes, avoided places).
    #[ts(type = "number")]
    pub not_scanned: u64,
    /// Findings of this scan, the withheld and the ignored ones included.
    pub findings: u32,
    /// Why a rescan read every folder; `None` when it did not.
    pub fallback: Option<FullScanReason>,
    pub phases: ScanPhases,
}

/// Milliseconds per phase; `total` is from `ScanStarted` to `ScanFinished` (the phases need not add up to it). A
/// phase that did not run is 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ScanPhases {
    /// The permissions and the tools checked.
    #[ts(type = "number")]
    pub access: u64,
    /// The walk, the modules' `on_match` included.
    #[ts(type = "number")]
    pub walk: u64,
    /// Every module's `finish`.
    #[ts(type = "number")]
    pub modules: u64,
    /// The claims resolved and the state committed, the cache's save included.
    #[ts(type = "number")]
    pub commit: u64,
    #[ts(type = "number")]
    pub total: u64,
}

/// The text of `ProblemKind::ScanStopped`.
pub fn scan_stopped_text() -> Text {
    Text::new(TextKey::from_valid("core.problem.scan-stopped".into()))
}

/// A problem of this session, kept for the Advanced page and the report. Its text holds no path.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
pub struct RecentProblem {
    pub at: Timestamp,
    pub kind: ProblemKind,
    pub text: Text,
}

/// What went wrong.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "kebab-case", rename_all_fields = "camelCase")]
pub enum ProblemKind {
    /// A module failed; the others finished.
    ModuleFailed { module: ModuleId },
    /// A scan stopped before its end.
    ScanStopped,
    /// `count` items of a cleanup failed the same way.
    CleanupFailed {
        failure: FailureKind,
        /// Items that failed this way in that cleanup.
        #[ts(type = "number")]
        count: u64,
    },
}

/// The problems of this session, the oldest first, and how many older ones were dropped.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
pub struct RecentProblems {
    pub problems: Vec<RecentProblem>,
    #[ts(type = "number")]
    pub dropped: u64,
}

/// The Mac's chip family.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Chip {
    AppleSilicon,
    Intel,
}

/// How the previous session ended, read from the clean-exit marker at launch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "kebab-case", rename_all_fields = "camelCase")]
pub enum PreviousExit {
    /// There was no previous session.
    First,
    Clean,
    /// The app did not end cleanly; `recorded_log` says whether it kept a log file.
    Unexpected {
        recorded_log: bool,
    },
}

/// The session log's state: whether it is also written to a file, and how many lines it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SessionLogState {
    pub recording: bool,
    #[ts(type = "number")]
    pub lines: u64,
    #[ts(type = "number")]
    pub dropped: u64,
}

/// Everything the Advanced page shows, from memory only.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Diagnostics {
    /// The macOS version, `15.2`; `None` when it cannot be read.
    pub macos: Option<String>,
    pub chip: Chip,
    pub previous_exit: PreviousExit,
    pub access: AccessStatus,
    pub last_scan: Option<LastScan>,
    pub problems: RecentProblems,
    pub log: SessionLogState,
}

/// Whether the home's paths are in a report.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum ReportPaths {
    /// Every path in the home is written as a placeholder.
    #[default]
    LeftOut,
    /// Paths in the home are written as `~/...`.
    InHome,
}

/// The id of one prepared report: what `save_report` writes is the text under this id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
pub struct ReportId(#[ts(type = "number")] u64);

impl ReportId {
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    pub const fn get(self) -> u64 {
        self.0
    }
}

/// A report's whole text, as it would be saved.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ReportPreview {
    pub id: ReportId,
    pub text: String,
    pub file_name: String,
}

/// How a save ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum ReportSaved {
    Saved,
    /// The user closed the save dialog.
    Cancelled,
}

#[cfg(test)]
mod tests {
    mod negative {
        use serde_json::json;

        use crate::{PreviousExit, ProblemKind, RecentProblems, ReportPaths, ScanPhases, ScanStats, SessionLogState};

        #[test]
        fn no_problems_and_a_first_launch_serialize_empty() {
            assert_eq!(
                serde_json::to_value(RecentProblems::default()).unwrap(),
                json!({ "problems": [], "dropped": 0 })
            );
            assert_eq!(serde_json::to_value(PreviousExit::First).unwrap(), json!({ "kind": "first" }));
            assert_eq!(serde_json::to_value(ProblemKind::ScanStopped).unwrap(), json!({ "kind": "scan-stopped" }));
        }

        #[test]
        fn a_log_that_is_not_recorded_says_so() {
            let state = SessionLogState { recording: false, lines: 0, dropped: 0 };

            assert_eq!(serde_json::to_value(state).unwrap(), json!({ "recording": false, "lines": 0, "dropped": 0 }));
        }

        #[test]
        fn an_unknown_report_paths_value_is_refused() {
            assert!(serde_json::from_value::<ReportPaths>(json!("everywhere")).is_err());
            assert_eq!(ReportPaths::default(), ReportPaths::LeftOut);
        }

        #[test]
        fn a_scan_that_read_nothing_serializes_zeros_and_no_fallback() {
            assert_eq!(
                serde_json::to_value(ScanStats::default()).unwrap(),
                json!({
                    "entries": 0,
                    "unreadable": 0,
                    "notScanned": 0,
                    "findings": 0,
                    "fallback": null,
                    "phases": { "access": 0, "walk": 0, "modules": 0, "commit": 0, "total": 0 },
                })
            );
            assert_eq!(ScanPhases::default().total, 0);
        }
    }

    mod positive {
        use serde_json::json;

        use crate::{
            Chip, FailureKind, FullScanReason, ModuleId, PreviousExit, ProblemKind, RecentProblem, RecentProblems,
            ReportId, ReportPaths, ReportPreview, ReportSaved, ScanPhases, ScanStats, Text, TextKey, Timestamp,
        };

        #[test]
        fn a_problem_serializes_its_kind_with_camel_case_fields() {
            let problems = RecentProblems {
                problems: vec![
                    RecentProblem {
                        at: Timestamp::from_secs(7),
                        kind: ProblemKind::ModuleFailed { module: ModuleId::new("docker").unwrap() },
                        text: Text::new(TextKey::new("docker.error.timeout").unwrap()),
                    },
                    RecentProblem {
                        at: Timestamp::from_secs(8),
                        kind: ProblemKind::CleanupFailed { failure: FailureKind::TrashRefused, count: 2 },
                        text: Text::new(TextKey::new("core.cleanup.failed.trash-refused").unwrap()),
                    },
                ],
                dropped: 3,
            };

            let value = serde_json::to_value(problems).unwrap();

            assert_eq!(value["dropped"], 3);
            assert_eq!(value["problems"][0]["kind"], json!({ "kind": "module-failed", "module": "docker" }));
            assert_eq!(
                value["problems"][1]["kind"],
                json!({ "kind": "cleanup-failed", "failure": "trash-refused", "count": 2 })
            );
        }

        #[test]
        fn the_previous_exit_chip_and_report_types_serialize_kebab_and_camel_case() {
            assert_eq!(
                serde_json::to_value(PreviousExit::Unexpected { recorded_log: true }).unwrap(),
                json!({ "kind": "unexpected", "recordedLog": true })
            );
            assert_eq!(serde_json::to_value(PreviousExit::Clean).unwrap(), json!({ "kind": "clean" }));
            assert_eq!(serde_json::to_value(Chip::AppleSilicon).unwrap(), json!("apple-silicon"));
            assert_eq!(serde_json::to_value(ReportPaths::InHome).unwrap(), json!("in-home"));
            assert_eq!(serde_json::from_value::<ReportPaths>(json!("left-out")).unwrap(), ReportPaths::LeftOut);
            assert_eq!(serde_json::to_value(ReportSaved::Cancelled).unwrap(), json!("cancelled"));
            assert_eq!(serde_json::from_value::<ReportId>(json!(4)).unwrap(), ReportId::new(4));
            assert_eq!(
                serde_json::to_value(ReportPreview {
                    id: ReportId::new(4),
                    text: "x".into(),
                    file_name: "Fresher report 2026-12-11.txt".into(),
                })
                .unwrap(),
                json!({ "id": 4, "text": "x", "fileName": "Fresher report 2026-12-11.txt" })
            );
        }

        #[test]
        fn stats_serialize_camel_case_numbers_and_the_fallback_reason() {
            let stats = ScanStats {
                entries: 1_200_000,
                unreadable: 3,
                not_scanned: 2,
                findings: 40,
                fallback: Some(FullScanReason::NoCache),
                phases: ScanPhases { access: 5, walk: 900, modules: 40, commit: 30, total: 1_000 },
            };

            assert_eq!(
                serde_json::to_value(stats).unwrap(),
                json!({
                    "entries": 1_200_000,
                    "unreadable": 3,
                    "notScanned": 2,
                    "findings": 40,
                    "fallback": "no-cache",
                    "phases": { "access": 5, "walk": 900, "modules": 40, "commit": 30, "total": 1_000 },
                })
            );
        }
    }
}
