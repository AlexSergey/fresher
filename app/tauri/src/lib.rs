//! The Tauri 2 shell of Fresher: the composition root and thin commands over the engine.

#![forbid(unsafe_code)]

#[cfg(any(debug_assertions, test))]
mod adapters;
mod apps_commands;
#[cfg(test)]
#[path = "../build/flags.rs"]
mod build_flags;
mod commands;
mod compose;
#[cfg(debug_assertions)]
mod demo;
#[cfg(debug_assertions)]
mod dev_fresh;
#[cfg(debug_assertions)]
mod dev_runs;
mod diagnostics;
#[cfg(debug_assertions)]
mod dry_run;
mod events;
mod flags;
mod former_data;
mod identity;
mod instance;
mod largest_commands;
mod navigation;
mod own_data;
#[cfg(debug_assertions)]
mod pretend_access;
#[cfg(debug_assertions)]
mod sandbox;
mod settings_commands;
mod shell;
mod start_failure;
mod storage_commands;
#[cfg(test)]
mod testing;

use std::sync::Arc;

use fresher_diagnostics::SessionLog;
use tauri::Manager;

/// Sandbox mode, for the autotests of the sandboxes: debug builds only.
#[cfg(debug_assertions)]
pub use sandbox::{
    SandboxEngineError, SandboxMode, SandboxPorts, SandboxRefusal, SandboxTrash, access_of, sandbox_engine,
};

/// Builds and runs the app until its window is closed; opening it again brings that window forward instead, and a
/// second process does not start (`instance`).
pub fn run() -> Result<(), tauri::Error> {
    // First: every line of the session is kept from here on, and a panic is logged.
    let log = diagnostics::install();
    let app = tauri::Builder::default()
        // The window never leaves the app's own page.
        .plugin(navigation::guard())
        // The folder picker, called from Rust only: the web view is granted none of its commands.
        .plugin(tauri_plugin_dialog::init())
        .menu(shell::menu)
        .on_menu_event(|app, event| shell::on_menu_event(app, &event))
        .setup(move |app| {
            // A failed start ends the app after a native message; setup itself succeeds so the event loop runs and
            // the message can show.
            if let Err(error) = start(app, &log) {
                start_failure::report(app.handle(), &*error);
            }
            Ok(())
        })
        .invoke_handler(invoke_handler())
        .build(tauri::generate_context!())?;
    app.run(|app, event| shell::on_run_event(app, &event));
    Ok(())
}

/// The app's handler of the UI's calls: [`handler`], with a development build's observers before each command.
fn invoke_handler<R: tauri::Runtime>() -> impl Fn(tauri::ipc::Invoke<R>) -> bool + Send + Sync + 'static {
    let handler = handler();
    move |invoke| {
        // A development build records the actions the UI asks for, before they run.
        #[cfg(debug_assertions)]
        dev_runs::commands::observe(&invoke.message);
        // A development build pretending no Full Disk Access stops pretending on the user's Check again.
        #[cfg(debug_assertions)]
        pretend_access::observe(&invoke.message);
        handler(invoke)
    }
}

/// Every command the UI may call. Each is an action or a read of `dev_runs::commands`, which a test checks.
fn handler<R: tauri::Runtime>() -> impl Fn(tauri::ipc::Invoke<R>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        commands::app_info,
        commands::subscribe,
        commands::start_scan,
        commands::cancel_scan,
        commands::get_overview,
        commands::get_history,
        commands::compare_scans,
        commands::get_modules,
        commands::get_findings,
        commands::get_settings,
        commands::update_setting,
        commands::reset_settings,
        commands::get_agreement,
        commands::accept_agreement,
        commands::get_onboarding,
        commands::answer_onboarding,
        commands::ignore,
        commands::restore_ignored,
        settings_commands::pick_folder,
        settings_commands::get_own_data,
        storage_commands::get_storage_map,
        storage_commands::get_storage_meaning,
        largest_commands::get_largest,
        largest_commands::get_largest_place,
        largest_commands::pick_own_item,
        largest_commands::get_largest_folders,
        largest_commands::reveal_node,
        apps_commands::get_apps,
        apps_commands::get_app,
        apps_commands::reveal_app,
        apps_commands::prepare_uninstall,
        commands::get_dictionary,
        commands::get_access_status,
        commands::refresh_access,
        commands::probe_system_access,
        commands::open_access_settings,
        commands::open_website,
        commands::reveal_finding,
        commands::check_insights,
        commands::relaunch,
        commands::prepare_cleanup,
        commands::discard_cleanup,
        commands::confirm_cleanup,
        commands::cancel_cleanup,
        commands::get_cleanups,
        commands::get_cleanup,
        commands::put_back,
        commands::reveal_in_trash,
        commands::get_trash,
        commands::open_trash,
        commands::quit_after_cleanup,
        diagnostics::commands::record_session_log,
        diagnostics::commands::get_previous_exit,
        diagnostics::commands::get_diagnostics,
        diagnostics::commands::prepare_report,
        diagnostics::commands::save_report,
        settings_commands::clear_scan_cache,
        #[cfg(debug_assertions)]
        demo::demo_play,
        #[cfg(debug_assertions)]
        demo::demo_finished,
    ]
}

/// Everything the app does at start, with the session's `log`; any error ends the app after the native message.
fn start(app: &mut tauri::App, log: &Arc<SessionLog>) -> Result<(), Box<dyn std::error::Error>> {
    identity::check(&app.config().identifier, cfg!(debug_assertions), identity::Page::of_this_build())?;
    let data = app.path().app_data_dir()?;
    // Before anything else is read or written: a second process stops here. The folder is the identifier's, also in
    // sandbox mode, so a sandbox launch and a development one never run side by side.
    let first_start = former_data::is_first_start(&data);
    let identity_folder = fresher_store::DataFolder::open(&data)?;
    app.manage(instance::InstanceLock::take(identity_folder.path())?);
    // Right after the lock, so a second process never touches the marker; ended on every way out (`shell::on_exit`).
    app.manage(diagnostics::Session::begin(Arc::clone(log), &identity_folder));
    // Once, on the release id's first start: the former id's settings and journal, before anything reads them.
    if first_start {
        former_data::carry_over_at_start(&app.config().identifier, &identity_folder);
    }
    // The app's one home lookup: everything else gets the home injected.
    #[expect(clippy::disallowed_methods, reason = "the home folder is looked up once, in the app's setup")]
    let home = app.path().home_dir()?;
    // The log writes the home, as the disk spells it, as `~` from here on.
    log.set_home(&compose::disk_home(home.clone()));
    // In a development build, `FRESHER_SANDBOX` moves the whole app into a sandbox folder; a refusal stops
    // the start rather than run anywhere else.
    let start = compose::start(data, home, |name| std::env::var_os(name))?;
    let compose::Start {
        engine,
        data_folder,
        home,
        build,
        flags,
        #[cfg(debug_assertions)]
        run,
        #[cfg(debug_assertions)]
        demo,
        #[cfg(debug_assertions)]
        pretend,
    } = start;
    #[cfg(debug_assertions)]
    if let Some(switch) = pretend {
        app.manage(switch);
    }
    // Demo mode sizes and places the window before the UI asks for its scenario; every development build manages
    // the mode, `None` without `FRESHER_DEMO`.
    #[cfg(debug_assertions)]
    if let Some(mode) = &demo
        && let Some(window) = app.get_webview_window(shell::MAIN_WINDOW)
    {
        mode.place(&window);
    }
    #[cfg(debug_assertions)]
    app.manage(demo);
    #[cfg(debug_assertions)]
    let recorded = run.map(|run| {
        let events = engine.subscribe();
        app.manage(dev_runs::DevRuns::new(run));
        events
    });
    // Nothing runs at start: no scan and no restore of the last result. Every read of the disk begins with the user's
    // press (the user, 2026-11-25).
    app.manage(engine);
    #[cfg(debug_assertions)]
    if let Some(events) = recorded {
        dev_runs::follow(app.handle().clone(), events);
    }
    app.manage(build);
    app.manage(flags);
    app.manage(settings_commands::HomeFolder(home));
    app.manage(events::EventForwarder::default());
    app.manage(fresher_store::DataFolder::open(data_folder)?);
    Ok(())
}
