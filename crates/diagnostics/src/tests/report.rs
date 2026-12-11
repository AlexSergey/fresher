//! The report: its privacy, its headings and its golden text.
//!
//! `UPDATE_GOLDEN=1 cargo nextest run -p fresher-diagnostics report` rewrites `tests/golden/report.md`; the diff is
//! reviewed.

use std::path::PathBuf;

use crate::{LogField, LogLine, LogValue, ReportInput};
use fresher_core::{
    Access, AccessStatus, Capability, CapabilityState, Chip, Coverage, Dictionary, FailureKind, FullScanReason,
    GuardedFolder, LastScan, ModuleId, PreviousExit, ProblemKind, RecentProblem, RecentProblems, ScanId, ScanKind,
    ScanOutcome, ScanPhases, ScanStats, Text, TextArg, TextKey, Timestamp, ToolId,
};
use tracing::Level;

/// 2026-12-11T14:03:05Z.
const MADE: u64 = 1_796_997_785;
/// 2026-12-11T13:58:20Z.
const EARLIER: u64 = 1_796_997_500;

fn dictionary() -> Dictionary {
    Dictionary::parse(
        "docker",
        r#"{"docker.error.timeout": "Docker did not answer in time.", "docker.error.path": "Cannot read {path}.",
            "docker.note": "Docker is installed but not running"}"#,
    )
    .unwrap()
}

fn text(key: &str) -> Text {
    Text::new(TextKey::new(key).unwrap())
}

fn problem(at: u64, kind: ProblemKind, text: Text) -> RecentProblem {
    RecentProblem { at: Timestamp::from_secs(at), kind, text }
}

fn module_failed(text: Text) -> RecentProblem {
    problem(EARLIER, ProblemKind::ModuleFailed { module: ModuleId::new("docker").unwrap() }, text)
}

fn docker() -> Capability {
    Capability::Tool(ToolId::new("docker").unwrap())
}

fn access() -> AccessStatus {
    AccessStatus {
        capabilities: vec![
            CapabilityState::new(Capability::AllFiles, Access::Granted),
            CapabilityState::new(Capability::Folder(GuardedFolder::Desktop), Access::NotAsked),
            CapabilityState { capability: docker(), access: Access::Denied, note: Some(text("docker.note")) },
        ],
    }
}

fn names() -> Vec<(Capability, String)> {
    vec![
        (Capability::AllFiles, "Full Disk Access".into()),
        (Capability::Folder(GuardedFolder::Desktop), "Desktop folder".into()),
        (docker(), "Docker".into()),
    ]
}

fn scan() -> LastScan {
    LastScan {
        scan: ScanId::new(1),
        finished: Timestamp::from_secs(EARLIER),
        outcome: ScanOutcome::Completed,
        kind: ScanKind::Rescan { changed_folders: 4 },
        coverage: Coverage::default(),
        changed_since: None,
        settings_changed: false,
        stats: ScanStats {
            entries: 4_712_001,
            unreadable: 3,
            not_scanned: 2,
            findings: 412,
            fallback: None,
            phases: ScanPhases { access: 100, walk: 12_300, modules: 1_200, commit: 800, total: 14_600 },
        },
    }
}

fn line(at: u64, level: Level, message: &str, fields: &[(&str, LogValue)]) -> LogLine {
    let mut all = vec![LogField { name: "message".into(), value: LogValue::Plain(message.into()) }];
    all.extend(fields.iter().map(|(name, value)| LogField { name: (*name).into(), value: value.clone() }));
    LogLine { at: Timestamp::from_secs(at), level, target: "fresher_engine::session".into(), fields: all }
}

fn log() -> Vec<LogLine> {
    vec![
        line(EARLIER - 19, Level::INFO, "scan started", &[("scan", LogValue::Plain("1".into()))]),
        line(EARLIER, Level::WARN, "a module failed", &[("module", LogValue::Plain("docker".into()))]),
        line(EARLIER + 1, Level::INFO, "reading", &[("root", LogValue::InHome("~/Projects/app".into()))]),
    ]
}

/// A report input that holds the parts the test gives it, everything else empty.
struct Parts {
    dictionary: Dictionary,
    access: AccessStatus,
    names: Vec<(Capability, String)>,
    last_scan: Option<LastScan>,
    problems: RecentProblems,
    log: Vec<LogLine>,
    previous_log: Vec<String>,
}

impl Parts {
    fn empty() -> Self {
        Self {
            dictionary: dictionary(),
            access: AccessStatus::default(),
            names: Vec::new(),
            last_scan: None,
            problems: RecentProblems::default(),
            log: Vec::new(),
            previous_log: Vec::new(),
        }
    }

    fn full() -> Self {
        Self {
            dictionary: dictionary(),
            access: access(),
            names: names(),
            last_scan: Some(scan()),
            problems: RecentProblems {
                problems: vec![
                    module_failed(text("docker.error.timeout")),
                    problem(
                        EARLIER + 2,
                        ProblemKind::CleanupFailed { failure: FailureKind::TrashRefused, count: 2 },
                        text("docker.error.timeout"),
                    ),
                ],
                dropped: 1,
            },
            log: log(),
            previous_log: vec![
                "2026-12-11T13:00:01Z INFO fresher_engine::session scan started scan=1".into(),
                "2026-12-11T13:00:02Z INFO fresher_engine::session reading root=~/Projects/app".into(),
            ],
        }
    }

    fn render(&self, paths: fresher_core::ReportPaths) -> String {
        crate::Report::render(&self.input(), paths)
    }

    fn input(&self) -> ReportInput<'_> {
        ReportInput {
            made: Timestamp::from_secs(MADE),
            version: "0.4.0",
            build: "release",
            macos: Some("15.2"),
            chip: Chip::AppleSilicon,
            previous_exit: PreviousExit::Unexpected { recorded_log: true },
            access: &self.access,
            capability_names: &self.names,
            last_scan: self.last_scan.as_ref(),
            problems: &self.problems,
            dictionary: &self.dictionary,
            log: &self.log,
            log_dropped: 0,
            recording: false,
            previous_log: &self.previous_log,
        }
    }
}

fn assert_no_foreign_path(text: &str) {
    for forbidden in ["/Users/", "/Volumes/", "/private/"] {
        assert!(!text.contains(forbidden), "{forbidden} in:\n{text}");
    }
}

mod negative {
    use fresher_core::ReportPaths::{InHome, LeftOut};

    use super::*;

    #[test]
    fn left_out_holds_no_home_path_at_all() {
        let report = Parts::full().render(LeftOut);

        assert!(!report.contains("~/"), "{report}");
        assert!(report.contains("<a path in your home>"));
    }

    #[test]
    fn a_path_in_a_problem_text_or_a_capability_name_never_reaches_the_report() {
        let mut parts = Parts::full();
        parts.problems.problems.push(module_failed(
            text("docker.error.path").with("path", TextArg::Path(PathBuf::from("/Users/anna/secret"))),
        ));
        parts.names = vec![(Capability::AllFiles, "/Volumes/Backup/Full".into())];
        parts.access.capabilities[1].note =
            Some(text("docker.error.path").with("path", TextArg::Text("/private/x".into())));

        for paths in [LeftOut, InHome] {
            let report = parts.render(paths);

            assert_no_foreign_path(&report);
            assert!(report.contains("<left out>"));
        }
    }

    #[test]
    fn the_reason_of_a_full_scan_never_shows_its_payload() {
        let mut parts = Parts::full();
        let reason = FullScanReason::CheckFailed(fresher_core::CheckFailure {
            folder: PathBuf::from("/Users/anna/Secret Folder"),
            difference: fresher_core::CheckDifference::EntryAdded(PathBuf::from("diary.txt")),
            folders: 1,
        });
        parts.last_scan.as_mut().unwrap().stats.fallback = Some(reason);

        let report = parts.render(InHome);

        assert!(report.contains("a check found a change the journal did not report"));
        assert!(!report.contains("Secret") && !report.contains("diary") && !report.contains("anna"), "{report}");
    }

    #[test]
    fn an_empty_input_renders_every_heading_with_its_nothing_line() {
        let mut parts = Parts::empty();
        parts.previous_log = Vec::new();

        let report = parts.render(LeftOut);

        for expected in [
            "## Fresher and this Mac",
            "## Permissions\n- No permissions checked yet.",
            "## The last scan\n- No scan yet in this session.",
            "## Recent problems\n- No problems in this session.",
            "## Session log\n0 lines, none dropped; recorded to a file: no.",
        ] {
            assert!(report.contains(expected), "{expected}\n{report}");
        }
        assert!(!report.contains("## The log of the session"), "{report}");
    }

    #[test]
    fn a_previous_log_with_no_lines_adds_no_heading() {
        let mut parts = Parts::empty();
        parts.previous_log = vec!["2026-12-11T13:00:01Z INFO x reading /Users/anna/x".into()];

        let report = parts.render(InHome);

        assert!(!report.contains("The log of the session"), "{report}");
        assert_no_foreign_path(&report);
    }

    #[test]
    fn a_previous_line_with_a_path_outside_the_home_is_dropped_or_masked_in_both_modes() {
        let mut parts = Parts::full();
        parts.previous_log = vec![
            "2026-12-11T13:00:01Z INFO x reading /Users/anna/a".into(),
            "2026-12-11T13:00:02Z INFO x reading root=~/a /Volumes/Backup/b".into(),
            "2026-12-11T13:00:03Z INFO x climbing root=~/a/../../etc".into(),
            "2026-12-11T13:00:04Z INFO x kept".into(),
        ];

        for paths in [LeftOut, InHome] {
            let report = parts.render(paths);

            assert_no_foreign_path(&report);
            assert!(report.ends_with("INFO x kept\n"), "{report}");
            assert!(!report.contains("climbing"), "{report}");
        }
    }

    #[test]
    fn left_out_replaces_a_previous_path_run_up_to_the_next_field() {
        let mut parts = Parts::empty();
        parts.previous_log = vec![
            "2026-12-11T13:00:01Z INFO x reading ~/My Docs/a b/c module=docker".into(),
            "2026-12-11T13:00:02Z INFO x home home=~".into(),
        ];

        let report = parts.render(LeftOut);

        assert!(report.contains("INFO x reading <a path in your home> module=docker\n"), "{report}");
        assert!(report.contains("INFO x home home=<a path in your home>\n"), "{report}");
        assert!(!report.contains('~'), "{report}");
        assert!(!report.contains("Docs"), "{report}");
    }

    #[test]
    fn in_home_drops_a_previous_run_with_a_slash_after_punctuation_or_a_tilde() {
        for tail in
            ["~/a,/Users/bob", "~/a~/Users/bob", "~/a@/Volumes/x", "~/a&/private/etc", "~/a+/Users/bob", "~/a/%2E%2E/b"]
        {
            let mut parts = Parts::empty();
            parts.previous_log = vec![format!("2026-12-11T13:00:01Z INFO x reading root={tail}")];

            let report = parts.render(InHome);

            assert_no_foreign_path(&report);
            assert!(!report.contains("The log of the session"), "{tail}: {report}");
        }
    }

    #[test]
    fn a_bare_home_value_or_an_escaped_punctuation_cannot_carry_a_path_into_a_previous_line() {
        for rest in [
            "home=~ a/Users/bob",
            "home=~\ta/Volumes/x",
            "x a=~/ok b=~ c/Users/x",
            "root=~/a%2C/Users/b",
            "root=~/a%40/Volumes/b",
        ] {
            let mut parts = Parts::empty();
            parts.previous_log = vec![format!("2026-12-11T13:00:01Z INFO x reading {rest}")];

            for paths in [LeftOut, InHome] {
                let report = parts.render(paths);

                assert_no_foreign_path(&report);
                assert!(paths == LeftOut || !report.contains("The log of the session"), "{rest}: {report}");
            }
        }
    }

    #[test]
    fn in_home_drops_a_previous_run_that_is_not_one_path() {
        let mut parts = Parts::empty();
        parts.previous_log = vec!["2026-12-11T13:00:01Z INFO x root=~/a ~/b /c".into()];

        assert!(!parts.render(InHome).contains("The log of the session"));
    }
}

mod positive {
    use fresher_core::ReportPaths::{InHome, LeftOut};

    use super::*;

    #[test]
    fn the_full_report_is_the_golden_text() {
        let actual = Parts::full().render(LeftOut);
        let golden = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden/report.md");

        if std::env::var_os("UPDATE_GOLDEN").is_some() {
            std::fs::write(&golden, &actual).unwrap();
            return;
        }
        let expected = std::fs::read_to_string(&golden).unwrap();
        assert_eq!(actual, expected, "the report differs from {}", golden.display());
    }

    #[test]
    fn in_home_puts_the_path_back_where_it_was() {
        let report = Parts::full().render(InHome);

        assert!(report.contains("INFO fresher_engine::session reading root=~/Projects/app\n"));
        assert!(report.contains("Paths in your home folder are written as ~/…"));
        assert_no_foreign_path(&report);
    }

    #[test]
    fn the_phase_times_read_in_seconds_with_one_decimal() {
        let report = Parts::full().render(LeftOut);

        assert!(
            report.contains("- Times: permissions 0.1 s, walk 12.3 s, modules 1.2 s, commit 0.8 s, in all 14.6 s\n"),
            "{report}"
        );
    }

    #[test]
    fn counts_have_a_thin_space_between_the_thousands_and_agree_in_number() {
        let mut parts = Parts::full();
        let stats = &mut parts.last_scan.as_mut().unwrap().stats;
        stats.unreadable = 1;
        stats.findings = 1;

        let report = parts.render(LeftOut);

        assert!(report.contains("Read 4\u{2009}712\u{2009}001 entries; 1 folder could not be read;"), "{report}");
        assert!(report.contains("; 1 finding\n"), "{report}");
    }

    #[test]
    fn a_full_scan_says_why_without_its_payload() {
        let mut parts = Parts::full();
        parts.last_scan.as_mut().unwrap().kind = ScanKind::Full;
        parts.last_scan.as_mut().unwrap().stats.fallback = Some(FullScanReason::TooManyChanges);

        let report = parts.render(LeftOut);

        assert!(report.contains("a full scan, completed"), "{report}");
        assert!(report.contains("- Every folder was read because too many folders changed.\n"), "{report}");
    }

    #[test]
    fn the_file_name_is_the_day_of_the_report() {
        assert_eq!(crate::file_name(Timestamp::from_secs(MADE)), "Fresher report 2026-12-11.txt");
    }
}
