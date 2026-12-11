//! The diagnostics commands of the session: what the Advanced page shows, the report the user reads and saves, the
//! log recorded to a file, and how the last session ended.
#![expect(clippy::needless_pass_by_value, reason = "Tauri hands a command its state and inputs by value")]

use std::path::{Path, PathBuf};

use fresher_core::{
    Build, Capability, CapabilityText, Chip, CommandError, Diagnostics, PreviousExit, Refusal, ReportId, ReportPaths,
    ReportPreview, ReportSaved, SessionLogState,
};
use fresher_diagnostics::{Report, ReportInput, file_name};
use fresher_engine::Engine;
use fresher_system::macos_version;
use tauri::{AppHandle, Runtime, State};
use tauri_plugin_dialog::DialogExt;

use super::{Kept, Session};

/// "Record a log file for this session": `on` starts writing the log to `session.log`, off closes the file and keeps
/// it. Held in memory only: every launch starts with it off.
#[tauri::command(async)]
pub(crate) fn record_session_log(session: State<'_, Session>, on: bool) -> Result<SessionLogState, Refusal> {
    session.record(on).map_err(Refusal::from)
}

/// How the session before this one ended.
#[tauri::command(async)]
pub(crate) fn get_previous_exit(session: State<'_, Session>) -> PreviousExit {
    session.previous_exit()
}

/// Everything the Advanced page shows, from memory only.
#[tauri::command(async)]
pub(crate) fn get_diagnostics(engine: State<'_, Engine>, session: State<'_, Session>) -> Result<Diagnostics, Refusal> {
    Ok(Diagnostics {
        macos: macos(),
        chip: chip(),
        previous_exit: session.previous_exit(),
        access: engine.access_status(),
        last_scan: engine.overview()?.last_scan,
        problems: engine.recent_problems(),
        log: session.log_state(),
    })
}

/// The report's whole text, kept under a new id: what `save_report` writes is this text, as the user saw it.
#[tauri::command(async)]
pub(crate) fn prepare_report(
    engine: State<'_, Engine>,
    session: State<'_, Session>,
    build: State<'_, Build>,
    paths: ReportPaths,
) -> ReportPreview {
    let made = engine.now();
    let access = engine.access_status();
    let last_scan = engine.overview().ok().and_then(|overview| overview.last_scan);
    let problems = engine.recent_problems();
    let names = capability_names(&engine, &access.capabilities);
    let lines = session.log().lines();
    let macos = macos();
    let input = ReportInput {
        made,
        version: env!("CARGO_PKG_VERSION"),
        build: build_name(&build),
        macos: macos.as_deref(),
        chip: chip(),
        previous_exit: session.previous_exit(),
        access: &access,
        capability_names: &names,
        last_scan: last_scan.as_ref(),
        problems: &problems,
        dictionary: engine.dictionary(),
        log: &lines,
        log_dropped: session.log().dropped(),
        recording: session.log_state().recording,
        previous_log: session.previous_log(),
    };
    let text = Report::render(&input, paths);
    let file_name = file_name(made);
    let id = session.keep_report(Kept { text: text.clone(), file_name: file_name.clone() });
    ReportPreview { id, text, file_name }
}

/// Writes the prepared report to the file the user picks in the system's save dialog. An id never prepared, or
/// replaced by a later report, is refused before the dialog opens.
#[tauri::command(async)]
pub(crate) fn save_report<R: Runtime>(
    app: AppHandle<R>,
    session: State<'_, Session>,
    id: ReportId,
) -> Result<ReportSaved, Refusal> {
    let kept = session.kept_report(id).ok_or(CommandError::ReportGone)?;
    let Some(path) = pick_save_path(&app, &kept.file_name) else {
        return Ok(ReportSaved::Cancelled);
    };
    write_report(&path, &kept.text)?;
    Ok(ReportSaved::Saved)
}

/// The file the user picks in the system's save dialog, `None` when it is cancelled.
fn pick_save_path<R: Runtime>(app: &AppHandle<R>, file_name: &str) -> Option<PathBuf> {
    app.dialog().file().add_filter("Text", &["txt"]).set_file_name(file_name).blocking_save_file()?.into_path().ok()
}

/// Writes exactly `text` to `path`. A failure is `Storage`, logged with the io error's kind only: its message names
/// the path.
pub(super) fn write_report(path: &Path, text: &str) -> Result<(), CommandError> {
    std::fs::write(path, text).map_err(|error| {
        tracing::warn!(kind = %error.kind(), "the report could not be saved");
        CommandError::Storage
    })
}

/// The macOS version as `<major>.<minor>`; `None` when it cannot be read.
fn macos() -> Option<String> {
    macos_version(Path::new("/")).map(|version| format!("{}.{}", version.major, version.minor))
}

fn chip() -> Chip {
    if cfg!(target_arch = "aarch64") { Chip::AppleSilicon } else { Chip::Intel }
}

const fn build_name(build: &Build) -> &'static str {
    match build {
        Build::Release => "release",
        Build::Development => "development",
        Build::Sandbox { .. } => "sandbox",
    }
}

/// The name of each system capability the status holds, as the Permissions page words it; a tool has none.
fn capability_names(engine: &Engine, states: &[fresher_core::CapabilityState]) -> Vec<(Capability, String)> {
    states
        .iter()
        .filter_map(|state| {
            let key = state.capability.text_key(CapabilityText::Name)?;
            let name = engine.dictionary().get(key.as_str())?;
            Some((state.capability, name.to_owned()))
        })
        .collect()
}
