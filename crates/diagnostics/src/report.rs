//! The bug report a user saves: plain text with Markdown headings, in English, built from what Fresher holds in
//! memory. Every text that is not the log passes the privacy rules again, with no home known: a value with a `/` is
//! left out whole.

use std::fmt::Write as _;

use fresher_core::{
    Access, AccessStatus, Capability, Chip, Dictionary, FailureKind, FullScanReason, LastScan, PreviousExit,
    ProblemKind, RecentProblem, RecentProblems, ReportPaths, ScanKind, ScanOutcome, ScanPhases, ScanStats, Timestamp,
};

use crate::english::english;
use crate::line::LogLine;
use crate::previous::previous_line;
use crate::redact::{LogValue, Redactor};
use crate::time::{day, hour_minute};

/// The thin space between the thousands of a number.
const THIN_SPACE: char = '\u{2009}';
const LEFT_OUT: &str = "<left out>";

/// Everything a report holds, borrowed from the app's state.
#[derive(Debug)]
pub struct ReportInput<'a> {
    pub made: Timestamp,
    pub version: &'a str,
    /// `release`, `development` or `sandbox`.
    pub build: &'a str,
    /// The macOS version, `15.2`; `None` when it cannot be read.
    pub macos: Option<&'a str>,
    pub chip: Chip,
    pub previous_exit: PreviousExit,
    pub access: &'a AccessStatus,
    /// The name of each capability, as the Permissions page words it; one without a name shows its id.
    pub capability_names: &'a [(Capability, String)],
    pub last_scan: Option<&'a LastScan>,
    pub problems: &'a RecentProblems,
    pub dictionary: &'a Dictionary,
    pub log: &'a [LogLine],
    pub log_dropped: u64,
    /// Whether the log is also written to a file.
    pub recording: bool,
    /// The lines of the session that ended unexpectedly, as `session.log` holds them.
    pub previous_log: &'a [String],
}

/// The report's text.
#[derive(Debug)]
pub struct Report;

impl Report {
    /// The whole text of the report; `paths` says whether the paths in the home are written or left out.
    pub fn render(input: &ReportInput<'_>, paths: ReportPaths) -> String {
        let mut text = String::new();
        header(&mut text, input.made, paths);
        this_mac(&mut text, input);
        permissions(&mut text, input);
        last_scan(&mut text, input.last_scan);
        problems(&mut text, input.problems, input.dictionary);
        session_log(&mut text, input, paths);
        previous_session(&mut text, input.previous_log, paths);
        text
    }
}

/// `Fresher report 2026-12-11.txt`.
pub fn file_name(made: Timestamp) -> String {
    format!("Fresher report {}.txt", day(made))
}

fn header(text: &mut String, made: Timestamp, paths: ReportPaths) {
    let paths = match paths {
        ReportPaths::LeftOut => "Paths in your home folder are left out.",
        ReportPaths::InHome => "Paths in your home folder are written as ~/…; paths outside it are never included.",
    };
    let _ = write!(
        text,
        "# Fresher report\n\nMade on {} at {} UTC. Read it before you send it: Fresher sends nothing, you choose \
         what to do with it.\n{paths}\n",
        day(made),
        hour_minute(made),
    );
}

fn this_mac(text: &mut String, input: &ReportInput<'_>) {
    let chip = match input.chip {
        Chip::AppleSilicon => "Apple silicon",
        Chip::Intel => "Intel",
    };
    let macos = input.macos.map_or_else(|| "version not known".to_owned(), safe);
    text.push_str("\n## Fresher and this Mac\n");
    let _ = writeln!(text, "- Fresher {} ({})", safe(input.version), safe(input.build));
    let _ = writeln!(text, "- macOS {macos}, {chip}");
    if matches!(input.previous_exit, PreviousExit::Unexpected { .. }) {
        text.push_str("- The last session ended unexpectedly.\n");
    }
}

fn permissions(text: &mut String, input: &ReportInput<'_>) {
    text.push_str("\n## Permissions\n");
    if input.access.capabilities.is_empty() {
        text.push_str("- No permissions checked yet.\n");
    }
    for state in &input.access.capabilities {
        let name = input
            .capability_names
            .iter()
            .find(|(capability, _)| *capability == state.capability)
            .map_or_else(|| safe(capability_id(state.capability)), |(_, name)| safe(name));
        let note = state
            .note
            .as_ref()
            .and_then(|note| english(input.dictionary, note))
            .map_or_else(String::new, |note| format!(" ({})", safe(&note)));
        let _ = writeln!(text, "- {name}: {}{note}", access_phrase(state.access));
    }
}

fn capability_id(capability: Capability) -> &'static str {
    capability.id()
}

fn access_phrase(access: Access) -> &'static str {
    match access {
        Access::Granted => "allowed",
        Access::Denied => "not allowed",
        Access::NotAsked => "not asked yet",
        Access::Unknown => "not known",
        Access::NotApplicable => "not needed on this Mac",
    }
}

fn last_scan(text: &mut String, scan: Option<&LastScan>) {
    text.push_str("\n## The last scan\n");
    let Some(scan) = scan else {
        text.push_str("- No scan yet in this session.\n");
        return;
    };
    let kind = match scan.kind {
        ScanKind::Full => "a full scan",
        ScanKind::Rescan { .. } => "a rescan",
    };
    let _ = writeln!(
        text,
        "- Finished {} {} UTC: {kind}, {}",
        day(scan.finished),
        hour_minute(scan.finished),
        outcome_phrase(&scan.outcome)
    );
    let ScanStats { entries, unreadable, not_scanned, findings, fallback, phases } = &scan.stats;
    let _ = writeln!(
        text,
        "- Read {} {}; {} {} could not be read; {} not entered on purpose; {} {}",
        group(*entries),
        plural(*entries, "entry", "entries"),
        group(*unreadable),
        plural(*unreadable, "folder", "folders"),
        group(*not_scanned),
        group(u64::from(*findings)),
        plural(u64::from(*findings), "finding", "findings"),
    );
    if let Some(reason) = fallback {
        let _ = writeln!(text, "- Every folder was read because {}", fallback_phrase(reason));
    }
    let _ = writeln!(text, "- Times: {}", times(phases));
}

fn outcome_phrase(outcome: &ScanOutcome) -> &'static str {
    match outcome {
        ScanOutcome::Completed => "completed",
        ScanOutcome::Partial => "completed, not every folder seen",
        ScanOutcome::Stopped => "stopped before its end",
        ScanOutcome::Failed { .. } => "failed",
    }
}

/// The kind of a reason only: its payload can hold a path or the names of entries.
fn fallback_phrase(reason: &FullScanReason) -> &'static str {
    match reason {
        FullScanReason::NoCache => "no earlier scan was kept.",
        FullScanReason::BrokenCache => "the kept scan could not be read.",
        FullScanReason::OtherFingerprint => "what Fresher looks for changed.",
        FullScanReason::OtherRoots => "the folders to scan changed.",
        FullScanReason::OtherAvoidList => "the places to avoid changed.",
        FullScanReason::OtherVolume => "a folder is on another volume than before.",
        FullScanReason::JournalGap(_) => "the disk's change journal could not be used.",
        FullScanReason::TooManyChanges => "too many folders changed.",
        FullScanReason::CheckFailed(_) => "a check found a change the journal did not report.",
        FullScanReason::AskedByUser => "a full scan was asked for.",
    }
}

fn times(phases: &ScanPhases) -> String {
    format!(
        "permissions {}, walk {}, modules {}, commit {}, in all {}",
        seconds(phases.access),
        seconds(phases.walk),
        seconds(phases.modules),
        seconds(phases.commit),
        seconds(phases.total),
    )
}

/// Milliseconds as seconds with one decimal.
fn seconds(millis: u64) -> String {
    let tenths = millis.saturating_add(50) / 100;
    format!("{}.{} s", tenths / 10, tenths % 10)
}

fn problems(text: &mut String, problems: &RecentProblems, dictionary: &Dictionary) {
    text.push_str("\n## Recent problems\n");
    if problems.problems.is_empty() {
        text.push_str("- No problems in this session.\n");
    }
    for problem in &problems.problems {
        let message = english(dictionary, &problem.text).unwrap_or_else(|| problem.text.key().as_str().to_owned());
        let _ = writeln!(text, "- {} {}: {}", hour_minute(problem.at), problem_code(problem), safe(&message));
    }
    if problems.dropped > 0 {
        let _ = writeln!(
            text,
            "- {} older {} not shown.",
            group(problems.dropped),
            if problems.dropped == 1 { "problem is" } else { "problems are" }
        );
    }
}

fn problem_code(problem: &RecentProblem) -> String {
    match &problem.kind {
        ProblemKind::ModuleFailed { module } => format!("module-failed ({})", safe(module.as_str())),
        ProblemKind::ScanStopped => "scan-stopped".to_owned(),
        ProblemKind::CleanupFailed { failure, count } => {
            format!(
                "cleanup-failed ({}, {} {})",
                failure_code(*failure),
                group(*count),
                plural(*count, "item", "items")
            )
        }
    }
}

fn failure_code(failure: FailureKind) -> &'static str {
    match failure {
        FailureKind::TrashRefused => "trash-refused",
        FailureKind::LandedElsewhere => "landed-elsewhere",
        FailureKind::DeleteFailed => "delete-failed",
        FailureKind::ToolFailed => "tool-failed",
        FailureKind::ToolMissing => "tool-missing",
        FailureKind::Partly => "partly",
        FailureKind::PartlyDeleted => "partly-deleted",
        FailureKind::DeletePartlyFailed => "delete-partly-failed",
    }
}

fn session_log(text: &mut String, input: &ReportInput<'_>, paths: ReportPaths) {
    let lines = input.log.len() as u64;
    let dropped = if input.log_dropped == 0 {
        "none dropped".to_owned()
    } else {
        format!("{} dropped", group(input.log_dropped))
    };
    let recorded = if input.recording { "yes" } else { "no" };
    let _ = write!(
        text,
        "\n## Session log\n{} {}, {dropped}; recorded to a file: {recorded}.\n",
        group(lines),
        plural(lines, "line", "lines"),
    );
    for line in input.log {
        text.push_str(&line.write(paths));
        text.push('\n');
    }
}

fn previous_session(text: &mut String, previous: &[String], paths: ReportPaths) {
    let lines: Vec<String> = previous.iter().filter_map(|line| previous_line(line, paths)).collect();
    if lines.is_empty() {
        return;
    }
    text.push_str("\n## The log of the session that ended unexpectedly\n");
    for line in lines {
        text.push_str(&line);
        text.push('\n');
    }
}

/// `value` on one line, or a placeholder when it holds a path: the report knows no home.
fn safe(value: &str) -> String {
    match Redactor::new(None).redact(value) {
        LogValue::Plain(value) => value.chars().map(|c| if c.is_control() { ' ' } else { c }).collect(),
        LogValue::InHome(_) | LogValue::LeftOut => LEFT_OUT.to_owned(),
    }
}

/// `1 204` with a thin space between the thousands.
fn group(number: u64) -> String {
    let digits = number.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(THIN_SPACE);
        }
        grouped.push(digit);
    }
    grouped
}

fn plural(count: u64, one: &'static str, many: &'static str) -> &'static str {
    if count == 1 { one } else { many }
}
