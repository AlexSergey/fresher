//! The lines of the session that ended unexpectedly, read back from `session.log`: written with the home as `~`, but
//! read from a file, so they pass the privacy rules again before they reach a report.

use fresher_core::ReportPaths;

use crate::redact::{MAX_VALUE_CHARS, slash_may_follow, slashes_decoded};

const IN_HOME: &str = "<a path in your home>";

/// `line` as the report shows it, or `None` when it must not be shown at all.
///
/// A `~/…` run (or a bare `~` value) goes on to the next ` <name>=` or the end of the line. With `LeftOut` every run
/// becomes a placeholder; with `InHome` it stays, if it is one path inside the home. A line that still holds a `/`
/// outside its runs, a `/..`, or a run that is not one path is dropped.
pub(crate) fn previous_line(line: &str, paths: ReportPaths) -> Option<String> {
    let line: String = slashes_decoded(&line.chars().take(MAX_VALUE_CHARS * 4).collect::<String>())
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    if line.contains("/..") {
        return None;
    }
    let mut written = String::with_capacity(line.len());
    let mut rest = line.as_str();
    let mut previous = None;
    while let Some(at) = next_run(rest, previous) {
        let (before, run) = rest.split_at(at);
        if before.contains('/') {
            return None;
        }
        let end = if run.starts_with("~/") { run_end(run) } else { 1 };
        let (run, after) = run.split_at(end);
        written.push_str(before);
        match paths {
            ReportPaths::LeftOut => written.push_str(IN_HOME),
            ReportPaths::InHome if is_one_path(run) => written.push_str(run),
            ReportPaths::InHome => return None,
        }
        previous = run.chars().next_back();
        rest = after;
    }
    if rest.contains('/') {
        return None;
    }
    written.push_str(rest);
    Some(written)
}

/// Where the next `~/` or bare `~` value starts in `text`; `previous` is the character before `text`.
fn next_run(text: &str, previous: Option<char>) -> Option<usize> {
    let mut before = previous;
    let mut characters = text.char_indices().peekable();
    while let Some((at, character)) = characters.next() {
        if character == '~' {
            let next = characters.peek().map(|(_, next)| *next);
            let bare = before == Some('=') && next.is_none_or(char::is_whitespace);
            if next == Some('/') || bare {
                return Some(at);
            }
        }
        before = Some(character);
    }
    None
}

/// The length of the run at the start of `run`: up to the next ` <name>=`, or the end.
fn run_end(run: &str) -> usize {
    let mut start = 0;
    for (index, segment) in run.split(' ').enumerate() {
        if index > 0 && starts_a_field(segment) {
            return start - 1;
        }
        start += segment.len() + 1;
    }
    run.len()
}

/// Whether `segment` begins with `<name>=`.
fn starts_a_field(segment: &str) -> bool {
    segment.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty() && name.chars().all(|character| character.is_alphanumeric() || character == '_')
    })
}

/// Whether `run` is `~` or `~/…` with every `/` after a character and an escape the redaction rules let a `/` follow;
/// the `~` counts only as the run's first character.
fn is_one_path(run: &str) -> bool {
    run.char_indices()
        .all(|(at, character)| character != '/' || at == 1 || at > 1 && run.get(..at).is_some_and(slash_may_follow))
        && run.starts_with('~')
}
