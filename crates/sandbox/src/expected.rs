use std::fmt::Write as _;
use std::path::Path;
use std::time::SystemTime;

use fresher_core::history::HistoryRules;
use fresher_core::{
    Access, Capability, ChoiceView, DangerLevel, Dictionary, HighLevel, InsightSection, LeftOutKind, ModuleId, Sizes,
    SkipCode, SystemVersion, Timestamp, UninstallChoice, core_dictionary, step_key,
};
use fresher_diagnostics::utc_date;
use fresher_testing::{AppBundle, Stated, StatedFlag, StatedKind, StatedOwner};

use crate::generate::LeftOutFile;
use crate::stated_process::StatedProcess;
use crate::stated_system::StatedSystem;
use crate::world::folder_name;
use crate::{
    AfterCleanup, Case, CaseFile, CaseKind, ChangedDirection, ChangedExpectation, Cleaned, Earlier, Expectation,
    FoundExpectation, FoundPattern, GrewExpectation, GrewKind, HeldExpectation, InsightExpectation, LargestExpectation,
    LeftOutExpectation, MapExpectation, MapPartName, Shown, SuggestionLine, Uninstall, UninstallExpectation,
};

/// The header's sentence on the agreement every fresh sandbox asks for before its first cleanup.
const AGREEMENT: &str = "\nBefore the first cleanup, a fresh sandbox asks you to accept the short agreement: Not now starts \
                         nothing; I understand goes on to the confirmation.\n";

/// The header's sentence on the first-run screen every fresh sandbox opens on.
const FIRST_RUN: &str = "\nA fresh sandbox opens on the first-run screen: Skip for now goes on to Scan.\n";

/// The header's sentence on how Suggestions is laid out: the lines below name the tab.
const SUGGESTIONS: &str = "\nSuggestions shows one section at a time, each on its tab; one section alone has no tabs. On «Needs a step» and \
                           «Held back» the lines past the five largest are behind «Show … more», and the small ones \
                           are not listed: the last line says how many. A line that takes nothing on the disk does \
                           not show.\n";

/// The header's warning on a sandbox of several case files, which share one world; `{}` is the files whose world joins
/// the others'.
const SHARED_WORLD: &str = "\n**Several case files share this sandbox's one world.** The apps they install or open, Spotlight being \
                            off and the access they set join, so a case of one file can show differently here than \
                            its own file expects; this list is not exact where they do. For a check by hand use a \
                            feature's own sandbox: `npm run sandbox -- <name>`. Files whose world joins the others': {}.\n";

/// The line under a High positive of a file the autotest runs with High offered.
const SHOWN_WHILE_OFFERED: &str = "Shown in the app only while the build offers High (`flags.toml`, `high`).";

/// `EXPECTED.md`: per case file, one checkbox per case, negatives first, each with one plain sentence and, under it,
/// its apps (installed, open, or found by Spotlight elsewhere), whether it turns Spotlight off, which guarded folders
/// it allows, refuses or has not been asked for, the facts its files state (which Finder never shows; times counted
/// from `now`), its left-outs, where the storage map shows it, what the Largest screen shows of it and what the Apps
/// screen shows of its app and its uninstall does; then the command that
/// opens the app on the sandbox at `sandbox`. A demo world lists only its scenery cases' names: nothing it shows is
/// checked. A case file left out of the sandbox is named after them, with the path it clashed on.
pub(crate) fn checklist(files: &[CaseFile], left_out: &[LeftOutFile], sandbox: &Path, now: SystemTime) -> String {
    let texts = core_dictionary().ok();
    let mut text = String::from(
        "# What the sandbox must show\n\nOpen the app on this sandbox, scan, clean everything it offers, and tick each case.\n",
    );
    text.push_str(AGREEMENT);
    text.push_str(FIRST_RUN);
    text.push_str(SUGGESTIONS);
    if let Some(system) = files.iter().find_map(CaseFile::system) {
        let _ = write!(text, "{}", system_sentence(system));
    }
    let (header, since, oldest) = earlier_header(files, now);
    text.push_str(&header);
    if files.len() > 1 {
        let named: Vec<String> =
            files.iter().filter(|file| sets_the_world(file)).map(|file| format!("`{}`", file.feature())).collect();
        if !named.is_empty() {
            let _ = write!(text, "{}", SHARED_WORLD.replace("{}", &named.join(", ")));
        }
    }
    for file in files {
        if file.demo().is_some() {
            let _ = write!(text, "\n## {}\n\nA demo world: what it shows is not checked.\n\n", file.feature());
            for case in file.cases() {
                let _ = writeln!(text, "- {}", case.name());
            }
            continue;
        }
        let _ = write!(text, "\n## {}\n\nFrom `fixtures/sandboxes/{}.toml`.\n\n", file.feature(), file.feature());
        let ordered = [CaseKind::Negative, CaseKind::Positive, CaseKind::Scenery]
            .into_iter()
            .flat_map(|kind| file.cases().iter().filter(move |case| case.kind() == kind));
        for case in ordered {
            let _ = writeln!(text, "- [ ] **{}**: {}.", case.name(), sentence(case, file.module()));
            // The autotest offers High in this file; the app shows it only while its build offers High.
            let high = case.expect().is_some_and(|expect| expect.danger() == DangerLevel::High);
            if high && file.high() == HighLevel::Offered {
                let _ = writeln!(text, "  - {SHOWN_WHILE_OFFERED}");
            }
            for app in case.tree().apps() {
                let open = case.running_apps().any(|running| running.path == app.path);
                let _ = writeln!(text, "  - {}{}.", installed(app), if open { " (open)" } else { "" });
            }
            write_running(&mut text, case);
            for (name, _) in case.elsewhere() {
                let _ = writeln!(text, "  - Found by Spotlight outside the apps folders: {name}.");
            }
            if case.spotlight_off() {
                let _ = writeln!(
                    text,
                    "  - Spotlight is off: it cannot be asked in this sandbox, for every case file in it."
                );
            }
            for &(capability, access) in case.access() {
                let _ = writeln!(text, "  - {}.", access_sentence(capability, access));
            }
            if let Some(version) = case.macos() {
                let _ = writeln!(text, "  - The sandbox runs macOS {}.{}.", version.major, version.minor);
            }
            if !case.accounts().is_empty() {
                let mut names = case.accounts().to_vec();
                names.sort();
                names.dedup();
                let _ = writeln!(text, "  - Other accounts of this Mac: {}.", names.join(", "));
            }
            for (package, age) in case.receipts() {
                let _ =
                    writeln!(text, "  - Installer receipt: {package}, installed {age} before the sandbox was made.");
            }
            write_stated(&mut text, case, now);
            write_left_out_and_held(&mut text, case);
            if let Some(map) = case.map() {
                let _ = writeln!(text, "  - {}.", map_sentence(map));
            }
            if let Some(largest) = case.largest() {
                let _ = writeln!(text, "  - {}", largest_sentence(largest, texts.as_ref()));
            }
            if let Some(uninstall) = case.uninstall() {
                if let Some(row) = row_sentence(uninstall, case, texts.as_ref()) {
                    let _ = writeln!(text, "  - {row}");
                }
                let _ = writeln!(text, "  - {}", uninstall_sentence(uninstall, case, texts.as_ref()));
            }
            write_insights_and_changes(&mut text, case, &since, &oldest);
        }
    }
    if !left_out.is_empty() {
        text.push_str("\n## Case files left out\n\n");
        for file in left_out {
            let LeftOutFile { feature, first, path } = file;
            let _ = writeln!(
                text,
                "- `{feature}` is not in this sandbox: it writes `{}`, which `{first}` writes too; write it by name: \
                 `npm run sandbox -- {feature}`.",
                path.display()
            );
        }
    }
    let _ = write!(text, "\n## Open the app on it\n\n```sh\nnpm run dev:sandbox -- {}\n```\n", sandbox.display());
    text
}

/// One line for each path whose facts the case states, but one whose sentence would say nothing.
fn write_stated(text: &mut String, case: &Case, now: SystemTime) {
    for (path, stated) in case.tree().stated(now).unwrap_or_default() {
        let sentence = stated_sentence(&stated, now);
        if !sentence.is_empty() {
            let _ = writeln!(text, "  - `{}` stated: {sentence}.", path.display());
        }
    }
}

/// One line for each of the case's left-out and held expectations.
fn write_left_out_and_held(text: &mut String, case: &Case) {
    for left_out in case.left_out() {
        let _ = writeln!(text, "  - {}.", left_out_sentence(left_out));
    }
    for held in case.held() {
        let _ = writeln!(text, "  - {}.", held_sentence(held));
    }
}

/// One line for each insight the case expects, for each thing it expects to have grown, or not, since `since`, for
/// each it expects the comparison from the oldest scan, of the day `oldest`, to tell, or not, and for each it expects
/// History's findings to tell, or not.
fn write_insights_and_changes(text: &mut String, case: &Case, since: &str, oldest: &str) {
    for insight in case.insights() {
        let _ = writeln!(text, "  - {}", insight_sentence(insight));
    }
    for grew in case.grew() {
        let _ = writeln!(text, "  - {}", grew_sentence(grew, since));
    }
    for changed in case.changed() {
        let _ = writeln!(text, "  - {}", changed_sentence(changed, oldest, case.name()));
    }
    for found in case.found() {
        let _ = writeln!(text, "  - {}", found_sentence(found, case.name()));
    }
}

/// One line for each app open from no apps folder and each process the case states.
fn write_running(text: &mut String, case: &Case) {
    for app in case.running_elsewhere() {
        let _ = writeln!(text, "  - Open, not installed: {}.", app.name);
    }
    for process in case.processes() {
        let _ = writeln!(text, "  - Processes: {}.", process_sentence(process));
    }
}

/// A stated process: its name, its id when it states one, and where it works.
fn process_sentence(process: &StatedProcess) -> String {
    let pid = process.pid.map_or_else(String::new, |pid| format!(" (pid {pid})"));
    let place = match (&process.folder, process.other_user) {
        (_, true) => " of another user".to_owned(),
        (Some(folder), false) => format!(" in {}", folder.display()),
        (None, false) => " with no working folder to read".to_owned(),
    };
    format!("{}{pid}{place}", process.name)
}

/// Whether a case of the file installs or opens an app, turns Spotlight off or sets an access: what joins the world
/// every file of one sandbox shares.
fn sets_the_world(file: &CaseFile) -> bool {
    file.cases().iter().any(|case| {
        !case.tree().apps().is_empty()
            || case.running_apps().next().is_some()
            || !case.running_elsewhere().is_empty()
            || !case.processes().is_empty()
            || !case.elsewhere().is_empty()
            || case.spotlight_off()
            || !case.access().is_empty()
    })
}

/// What must happen to the case, in one sentence. A negative of a file that names its module reads "never offered by
/// `<module>`", one of a file with no module "never offered".
fn sentence(case: &Case, module: Option<ModuleId>) -> String {
    match case.expect() {
        None if case.kind() == CaseKind::Positive => match case.uninstall() {
            Some(uninstall) => format!("uninstalled on the Apps screen: `{}`", uninstall.app().display()),
            None if case.largest().is_some() => "a folder left alone, listed on Largest".to_owned(),
            None => String::new(),
        },
        None => {
            let by = module.map_or_else(String::new, |module| format!(" by `{}`", module.as_str()));
            format!("never offered{by}: {}; still there after the cleanup", top_paths(case))
        }
        Some(expect) => format!(
            "offered in *{}* ({}): `{}`; {}",
            expect.category().as_str(),
            danger_name(expect.danger()),
            expect.item().display(),
            after(expect)
        ),
    }
}

/// An app the case installs: `Installed: <name> <version>`, followed by ` (open)` when it runs.
fn installed(app: &AppBundle) -> String {
    match &app.version {
        Some(version) => format!("Installed: {} {version}", app.name),
        None => format!("Installed: {}", app.name),
    }
}

/// The header's paragraph on the system's holders a `[system]` states: under which section of Suggestions they show.
fn system_sentence(system: &StatedSystem) -> String {
    let mut stated = Vec::new();
    stated.extend(system.swap().map(|swap| format!("{} of swap in use (`swap`)", bytes(swap))));
    stated.extend(
        system.update().map(|update| format!("a macOS update of {} waiting (`pending-update`)", bytes(update))),
    );
    format!(
        "\nThe sandbox's Mac holds {}: after a scan, Suggestions shows each on the tab «Your data», with where to free \
         it; nothing of them can be selected.\n",
        stated.join(" and ")
    )
}

/// The header's sentence on the scan the sandbox already has in its history, made on the day `since`.
fn earlier_sentence(earlier: &Earlier, since: &str) -> String {
    let macos = earlier.macos().map_or_else(String::new, |version| format!(", on macOS {version},"));
    format!(
        "\nThe sandbox already has a scan of {since}{macos} in its history: after your scan, Clean up says what grew \
         since then.\n"
    )
}

/// The header's sentences on the earlier scans of the first file that states any, and the days what grew is told
/// since (the newest's) and a comparison is made from (the oldest's).
fn earlier_header(files: &[CaseFile], now: SystemTime) -> (String, String, String) {
    let earlier = files.iter().map(CaseFile::earlier).find(|earlier| !earlier.is_empty()).unwrap_or_default();
    let since = earlier.last().map(|newest| day(newest.at(now))).unwrap_or_default();
    let oldest = earlier.first().map(|oldest| day(oldest.at(now))).unwrap_or_default();
    let mut header = match earlier {
        [] => String::new(),
        [one] => earlier_sentence(one, &since),
        several => {
            let macos = files.iter().flat_map(CaseFile::cases).find_map(Case::macos);
            history_sentence(several, macos, now)
        }
    };
    let cleaned = files.iter().find(|file| !file.earlier().is_empty()).map(CaseFile::cleaned).unwrap_or_default();
    header.push_str(&cleaned_sentence(cleaned, now));
    (header, since, oldest)
}

/// The header's sentence on the cleanups the sandbox's journal already holds, oldest first; none when it holds none.
fn cleaned_sentence(cleaned: &[Cleaned], now: SystemTime) -> String {
    let dates: Vec<String> = cleaned.iter().map(|cleanup| day(cleanup.at(now))).collect();
    match cleaned {
        [] => String::new(),
        [_] => format!(
            "\nIts cleanup journal already holds 1 cleanup, of {}: History, Cleanups lists it; its item is not in the \
             Trash, so it cannot be put back.\n",
            joined(&dates)
        ),
        several => format!(
            "\nIts cleanup journal already holds {} cleanups, of {}: History, Cleanups lists them; their item is not \
             in the Trash, so it cannot be put back.\n",
            several.len(),
            joined(&dates)
        ),
    }
}

/// The header's sentences on the scans the sandbox already has in its history, oldest first, and on what the chart of
/// Disk over time draws once the user scans on macOS `macos` (the cases' own, when one states it): a dot per scan, a
/// dashed line between two scans with a volume further apart than the timeline's gap, a mark where macOS changed.
fn history_sentence(earlier: &[Earlier], macos: Option<SystemVersion>, now: SystemTime) -> String {
    let dates: Vec<String> = earlier
        .iter()
        .map(|scan| {
            let partial = if scan.partial() { " (not read in full)" } else { "" };
            format!("{}{partial}", day(scan.at(now)))
        })
        .collect();
    let at = |index: usize| earlier.get(index).map(|scan| scan.at(now).secs());
    let dashed: Vec<String> = (1..earlier.len())
        .filter(|&index| {
            let measured = earlier[index - 1].used_less().is_some() && earlier[index].used_less().is_some();
            let apart = at(index).zip(at(index - 1)).map(|(later, before)| later.saturating_sub(before));
            measured && apart.is_some_and(|apart| apart > HistoryRules::DEFAULT.gap)
        })
        .map(|index| {
            if index == 1 {
                "a dashed line between the first two".to_owned()
            } else {
                format!("a dashed line between the scans of {} and {}", dates[index - 1], dates[index])
            }
        })
        .collect();
    let mut known: Option<SystemVersion> = None;
    let marks: Vec<String> = earlier
        .iter()
        .map(Earlier::macos)
        .chain([macos])
        .filter_map(|version| {
            let mark = version.filter(|version| known.is_some_and(|before| before != *version));
            known = version.or(known);
            mark.map(|version| format!("the mark macOS {version}"))
        })
        .collect();
    let mut chart = vec![format!("{} dots", earlier.len() + 1)];
    chart.extend(dashed);
    chart.extend(marks);
    format!(
        "\nThe sandbox already has {} scans in its history, of {}: History, Disk over time shows them with the scan you \
         make. Disk over time shows {}.\n",
        earlier.len(),
        joined(&dates),
        joined(&chart)
    )
}

/// `items` in a sentence: `a`, `a and b`, `a, b and c`.
fn joined(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// What the comparison of the oldest earlier scan, of the day `oldest`, and the user's scan says of something; one not
/// listed gives its case's name as the reason.
fn changed_sentence(changed: &ChangedExpectation, oldest: &str, case: &str) -> String {
    let name = changed.name();
    let moved = match changed.direction() {
        ChangedDirection::Grew => "grew",
        ChangedDirection::Shrank => "shrank",
    };
    let said = if changed.shown() { format!("{name} {moved}.") } else { format!("{name} is not listed: {case}.") };
    format!("History, Compare two scans, from {oldest} to the scan you make: {said}")
}

/// What History's findings, Look at what keeps growing, say of something; one not listed gives its case's name as the
/// reason.
fn found_sentence(found: &FoundExpectation, case: &str) -> String {
    let name = found.name();
    let said = match (found.pattern(), found.shown()) {
        (FoundPattern::KeepsGrowing, true) => format!("{name} keeps growing."),
        (FoundPattern::CameBack, true) => format!("{name}: growing again after a cleanup."),
        (FoundPattern::KeepsGrowing, false) => format!("{name} is not listed as growing at each scan: {case}."),
        (FoundPattern::CameBack, false) => format!("{name} is not listed as growing again after a cleanup: {case}."),
    };
    format!("History, Look at what keeps growing: {said}")
}

/// What the first overview after the scan says of something's growth since the earlier scan of the day `since`.
fn grew_sentence(grew: &GrewExpectation, since: &str) -> String {
    let name = grew.name();
    match (grew.kind(), grew.shown()) {
        (GrewKind::App | GrewKind::Folder, true) => {
            format!("Clean up, What grew since {since}: {name} is listed.")
        }
        (GrewKind::App | GrewKind::Folder, false) => {
            format!("Clean up, What grew since {since}: {name} is not listed.")
        }
        (GrewKind::Category, true) => format!("On Clean up, the tile of '{name}' says it grew since {since}."),
        (GrewKind::Category, false) => format!("On Clean up, the tile of '{name}' does not say it grew."),
    }
}

/// The day of `time` as the app writes it, `Dec 6, 2026`, in UTC: near midnight the app's, in the Mac's own time zone,
/// may be the day beside it.
fn day(time: Timestamp) -> String {
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let (year, month, day) = utc_date(time);
    let month = (1..).zip(MONTHS).find(|&(number, _)| number == month).map_or("", |(_, name)| name);
    format!("{month} {day}, {year}")
}

/// `count` bytes, and in GiB when it is a whole number of them.
fn bytes(count: u64) -> String {
    const GIB: u64 = 1 << 30;
    if count > 0 && count.is_multiple_of(GIB) { format!("{} GiB", count / GIB) } else { format!("{count} bytes") }
}

/// What the case's left-out expectation says: the tab of Suggestions that shows it when the case states its kind, or that
/// none does when it states the line hidden, and the category and the reason named by their ids; a step tile is named by the English title the app shows, read from its
/// module's texts (its key when the module has none).
fn left_out_sentence(left_out: &LeftOutExpectation) -> String {
    let (category, items, reason) = (left_out.category().as_str(), left_out.items(), left_out.reason().as_str());
    if left_out.line() == Some(SuggestionLine::Hidden) {
        return format!(
            "Not on Suggestions, since it takes nothing on the disk: {reason} ({items} under '{category}')"
        );
    }
    if left_out.line() == Some(SuggestionLine::Small) {
        return format!("{}: {reason} ({items} under '{category}')", small(left_out.kind()));
    }
    let folded = folded(left_out.line());
    match left_out.kind() {
        None => format!("Under '{category}', {items} left out: {reason}"),
        Some(LeftOutKind::Kept) => {
            format!("Under '{category}', {items} kept: {reason}; shown on neither Clean up nor Suggestions")
        }
        Some(LeftOutKind::Recent) => format!(
            "On Suggestions, tab «Held back»{folded}, a line without a checkbox: {reason} ({items} under \
             '{category}'); a scan after enough days offers it"
        ),
        Some(LeftOutKind::NeedsStep) => format!(
            "On Suggestions, tab «Needs a step»{folded}, a tile titled {} with the size it frees ({items} under \
             '{category}', no checkbox): take the step, scan again, and it is offered",
            step_title(left_out.reason())
        ),
        Some(LeftOutKind::NeedsAdministrator | LeftOutKind::Locked) => {
            format!("On Suggestions, tab «Only you», a line without a checkbox: {reason} ({items} under '{category}')")
        }
    }
}

/// Where in its tab a line the case states as folded is; nothing for one in view or not stated.
const fn folded(line: Option<SuggestionLine>) -> &'static str {
    match line {
        Some(SuggestionLine::Folded) => ", behind «Show … more»",
        Some(SuggestionLine::InView | SuggestionLine::Small | SuggestionLine::Hidden) | None => "",
    }
}

/// Where a line the case states as small is: only in the number at the end of its tab.
const fn small(kind: Option<LeftOutKind>) -> &'static str {
    match kind {
        Some(LeftOutKind::NeedsStep) => {
            "Not listed on Suggestions, only counted at the end of «Needs a step», since it is small"
        }
        _ => "Not listed on Suggestions, only counted at the end of «Held back», since it is small",
    }
}

/// The title of the step tile of `reason`: «its English text» from its module's `locales/en.json` in the repository,
/// args as written; `` `<key>` `` when the module has no such text.
fn step_title(reason: &fresher_core::TextKey) -> String {
    let key = step_key(reason);
    let english = key.as_str().split('.').next().and_then(|module| {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("modules")
            .join(module)
            .join("locales")
            .join("en.json");
        let json = std::fs::read_to_string(path).ok()?;
        Dictionary::parse(module, &json).ok()?.get(key.as_str()).map(str::to_owned)
    });
    english.map_or_else(|| format!("`{}`", key.as_str()), |title| format!("«{title}»"))
}

/// What the case's held expectation says: the category is named by its id.
fn held_sentence(held: &HeldExpectation) -> String {
    if held.line() == Some(SuggestionLine::Small) {
        let small = small(Some(LeftOutKind::Recent));
        return format!("{small} ({} under '{}')", held.items(), held.category().as_str());
    }
    format!(
        "On Suggestions, tab «Held back»{}, a row with a checkbox, never ticked for you ({} under '{}'): tick it, and \
         Review asks the High tick before it goes",
        folded(held.line()),
        held.items(),
        held.category().as_str()
    )
}

/// What the sandbox answers for a guarded folder or other apps' data, in words.
fn access_sentence(capability: Capability, access: Access) -> String {
    let folder = match capability {
        Capability::Folder(folder) => folder_name(folder),
        // A case states only the folders and other apps' data (`stated_capability`); the rest read the same.
        Capability::OtherAppsData
        | Capability::AllFiles
        | Capability::Volume(_)
        | Capability::AppManagement
        | Capability::Tool(_) => "other apps' data",
    };
    match access {
        // A case states only the first three; the other two never reach a checklist and read as allowed and refused.
        Access::Granted | Access::NotApplicable => {
            format!("The sandbox allows {folder}; it is read once its switch in Settings → Permissions is on")
        }
        Access::Denied | Access::Unknown => format!("The sandbox refuses {folder}"),
        Access::NotAsked => format!(
            "The sandbox has not been asked for {folder}: turn its switch on in Settings → Permissions first, and \
             the sandbox allows it"
        ),
    }
}

/// What a path states instead of having it, in words: its kind, owner, flags, the space it takes on disk and its times.
fn stated_sentence(stated: &Stated, now: SystemTime) -> String {
    let mut parts = Vec::new();
    parts.extend(stated.kind.map(|kind| match kind {
        StatedKind::Socket => "a socket".to_owned(),
        StatedKind::Pipe => "a named pipe".to_owned(),
    }));
    parts.extend(stated.owner.map(|owner| match owner {
        StatedOwner::System => "owned by the system".to_owned(),
        StatedOwner::OtherUser => "owned by another user".to_owned(),
    }));
    parts.extend(stated.flags.iter().map(|flag| {
        match flag {
            StatedFlag::UserLock => "locked",
            StatedFlag::SystemLock => "locked by the system",
            StatedFlag::NoUnlink => "not removable",
            StatedFlag::Restricted => "guarded by the system",
        }
        .to_owned()
    }));
    parts.extend(stated.allocated.map(|size| format!("taking {} on disk", bytes(size.bytes()))));
    parts.extend(stated.changed.map(|time| format!("changed {}", when(time, now))));
    parts.extend(stated.accessed.map(|time| format!("last read {}", when(time, now))));
    parts.extend(stated.last_used.map(|time| format!("last used {}", when(time, now))));
    parts.extend(
        stated.installed_by.as_ref().map(|by| format!("installed by {} as `{}`", by.manager().name(), by.token())),
    );
    parts.join(", ")
}

/// `time` from `now`: "30 days ago", "2 hours ago", "90 seconds ago", or "in 2 days" after it.
fn when(time: Timestamp, now: SystemTime) -> String {
    let now = Timestamp::from_system_time(now).secs();
    let (seconds, after) = if time.secs() > now { (time.secs() - now, true) } else { (now - time.secs(), false) };
    let (count, unit) = match seconds {
        0 => return "now".into(),
        _ if seconds % 86_400 == 0 => (seconds / 86_400, "day"),
        _ if seconds % 3_600 == 0 => (seconds / 3_600, "hour"),
        _ => (seconds, "second"),
    };
    let unit = if count == 1 { unit.to_owned() } else { format!("{unit}s") };
    if after { format!("in {count} {unit}") } else { format!("{count} {unit} ago") }
}

/// What Suggestions shows of an expected insight: its section when the case states it, its card, its numbers, its
/// parts and their commands.
fn insight_sentence(insight: &InsightExpectation) -> String {
    let parts = match insight.parts() {
        0 => "its Details lists no part".to_owned(),
        parts => format!("its Details lists {parts} parts, {} with a command to copy", insight.commands()),
    };
    let copy = if insight.commands() > 0 { " Copy puts the command on the clipboard." } else { "" };
    let section = match insight.section() {
        None => "On Suggestions",
        Some(InsightSection::Tool) => "On Suggestions, tab «Your tools»",
        Some(InsightSection::Holder) => "On Suggestions, tab «Your data», with where to free it",
    };
    let numbers = match insight.figures() {
        1 => "1 number".to_owned(),
        figures => format!("{figures} numbers"),
    };
    format!(
        "{section}, the card «{}» shows {numbers}; {parts}.{copy} Nothing of it can be selected.",
        insight.identity()
    )
}

/// Where the overview's by-place view shows the case's files.
fn map_sentence(map: &MapExpectation) -> String {
    let at = map.at().display();
    match map.part() {
        MapPartName::YourFolders => {
            format!("on the overview, by place: `{at}` is in *Your folders*, nothing of it explained")
        }
        MapPartName::Explained => format!("on the overview, by place: `{at}` is explained"),
    }
}

/// What the Largest screen shows at the case's `at`, with the kind's name and the reason's sentence from the core's
/// dictionary (their ids when it cannot be read).
fn largest_sentence(largest: &LargestExpectation, texts: Option<&Dictionary>) -> String {
    let text = |key: fresher_core::TextKey| {
        texts.and_then(|texts| texts.get(key.as_str())).map_or_else(|| key.as_str().to_owned(), str::to_owned)
    };
    let at = largest.at().display();
    match largest.shown() {
        Shown::Offered => {
            let kind = largest.kind().map(|kind| format!(" as *{}*", text(kind.text_key()))).unwrap_or_default();
            let unpacked =
                largest.unpacked().map(|folder| format!(" It names `{folder}` beside it.")).unwrap_or_default();
            format!("On Largest, `{at}` is listed{kind} and can be chosen.{unpacked}")
        }
        Shown::Absent => format!("On Largest, nothing at or below `{at}` is listed."),
        Shown::Withheld => {
            let reason = largest.withheld().map(|reason| text(reason.text_key())).unwrap_or_default();
            format!("On Largest → Browse, `{at}` shows the note: {}.", reason.trim_end_matches('.'))
        }
        Shown::Listed => {
            let project = if largest.project() == Some(true) { " (a project)" } else { "" };
            format!("Largest, Folders: `{}` is listed{project}.", from_home(largest.at()))
        }
        Shown::Unlisted => format!("Largest, Folders: `{}` is not listed.", from_home(largest.at())),
        Shown::NotSeen => format!(
            "On Largest, nothing in `{at}` is listed, and the notice above the list says Fresher did not look there \
             and how to allow it."
        ),
    }
}

/// `at` as the screen shows it: from `~` when it is in the sandbox's home.
fn from_home(at: &Path) -> String {
    at.strip_prefix("home").map_or_else(|_| at.display().to_string(), |inside| format!("~/{}", inside.display()))
}

/// What the Apps screen shows of the case's app and what its uninstall does, with the reason's sentence and the
/// choice's label from the core's dictionary (their ids when it cannot be read); the app is named as its bundle names
/// it.
fn uninstall_sentence(uninstall: &UninstallExpectation, case: &Case, texts: Option<&Dictionary>) -> String {
    let text = |key: fresher_core::TextKey| {
        texts.and_then(|texts| texts.get(key.as_str())).map_or_else(|| key.as_str().to_owned(), str::to_owned)
    };
    let app = case.tree().apps().iter().find(|app| app.path == uninstall.app());
    let name = app.map_or_else(|| uninstall.app().display().to_string(), |app| app.name.clone());
    let paths = |paths: &[std::path::PathBuf]| -> String {
        paths.iter().map(|path| format!("`{}`", path.display())).collect::<Vec<_>>().join(", ")
    };
    match uninstall.expected() {
        Uninstall::NotListed => format!("Apps: `{name}` is not listed."),
        Uninstall::NotOffered(reason) => {
            let manager = app.and_then(|app| app.manager().ok().flatten());
            let manager = manager.map_or(fresher_core::Manager::Homebrew.name(), |by| by.manager().name());
            let sentence = text(reason.text_key()).replace("{manager}", manager);
            format!("Apps: `{name}` is shown and not offered: {sentence}")
        }
        Uninstall::Chosen { choice, trashed, kept } => {
            let stay = if kept.is_empty() { "nothing".to_owned() } else { paths(kept) };
            let refused = uninstall.refused().map_or_else(String::new, |refused| {
                format!(" \"{}\" is not offered, and its plan is refused.", text(refused.label_key()))
            });
            format!(
                "Apps: uninstall `{name}` with \"{}\": these go to the Trash: {}; these stay: {stay}. Then Cleanups → \
                 put back: all of them are back.{refused}",
                text(choice_label(*choice, uninstall)),
                paths(trashed)
            )
        }
    }
}

/// The label of `choice` on the app's page: keep-data on a copy macOS does not open removes only this copy.
fn choice_label(choice: UninstallChoice, uninstall: &UninstallExpectation) -> fresher_core::TextKey {
    match (choice, uninstall.summary()) {
        (UninstallChoice::KeepData, Some(_)) => ChoiceView::this_copy(Sizes::ZERO, 0, Vec::new()).label.key().clone(),
        _ => choice.label_key(),
    }
}

/// What the case states of the app's row on the Apps screen, its line and its size, with the line from the core's
/// dictionary (its id when it cannot be read); `None` when it states neither. The bundle is named, as copies of one
/// app share a name.
fn row_sentence(uninstall: &UninstallExpectation, case: &Case, texts: Option<&Dictionary>) -> Option<String> {
    if uninstall.size().is_none() && uninstall.summary().is_none() {
        return None;
    }
    let app = case.tree().apps().iter().find(|app| app.path == uninstall.app())?;
    let mut parts = Vec::new();
    if let Some(copy) = uninstall.summary() {
        let version = app.version.as_deref().or(app.build.as_deref()).unwrap_or_default();
        let line = copy.summary(&app.name, version);
        let template = texts.and_then(|texts| texts.get(line.key().as_str()));
        let said = template.map_or_else(
            || line.key().as_str().to_owned(),
            |template| template.replace("{app}", &app.name).replace("{version}", version),
        );
        parts.push(format!("says \"{said}\""));
    }
    if let Some(size) = uninstall.size() {
        parts.push(format!("takes {size} bytes on disk"));
    }
    Some(format!("Apps: the row of `{}` (`{}`) {}.", app.name, uninstall.app().display(), parts.join(" and ")))
}

/// The case's paths that are not below another of its paths, each in backticks.
fn top_paths(case: &Case) -> String {
    let paths: Vec<&Path> = case.tree().paths().collect();
    let top: Vec<String> = paths
        .iter()
        .filter(|path| !paths.iter().any(|other| other != *path && path.starts_with(other)))
        .map(|path| format!("`{}`", path.display()))
        .collect();
    top.join(", ")
}

fn after(expect: &Expectation) -> String {
    match expect.after() {
        AfterCleanup::InTrash => "in the sandbox's Trash after the cleanup".into(),
        AfterCleanup::Emptied => "kept and emptied by the cleanup, its contents in the sandbox's Trash".into(),
        AfterCleanup::Skipped(code) => format!("skipped by the cleanup (`{}`), still there", code_name(code)),
    }
}

/// The danger level's name, as the app shows it.
const fn danger_name(danger: DangerLevel) -> &'static str {
    match danger {
        DangerLevel::Safe => "Safe",
        DangerLevel::Low => "Low",
        DangerLevel::Medium => "Medium",
        DangerLevel::High => "High",
    }
}

/// The skip code's name in a case file's `reason` (`in-use`).
const fn code_name(code: SkipCode) -> &'static str {
    match code {
        SkipCode::NotInSandbox => "not-in-sandbox",
        SkipCode::OutsideRoots => "outside-roots",
        SkipCode::Protected => "protected",
        SkipCode::WholeFolder => "whole-folder",
        SkipCode::Ignored => "ignored",
        SkipCode::ThroughLink => "through-link",
        SkipCode::Vanished => "vanished",
        SkipCode::OtherVolume => "other-volume",
        SkipCode::Replaced => "replaced",
        SkipCode::KindChanged => "kind-changed",
        SkipCode::NotRemovable => "not-removable",
        SkipCode::MissingCapability => "missing-capability",
        SkipCode::InUse => "in-use",
        SkipCode::Grown => "grown",
        SkipCode::Changed => "changed",
        SkipCode::NoTrash => "no-trash",
        SkipCode::Covered => "covered",
        SkipCode::NotTheSubject => "not-the-subject",
        SkipCode::ForcedTool => "forced-tool",
        SkipCode::DryRun => "dry-run",
        SkipCode::CheckFailed => "check-failed",
    }
}

#[cfg(test)]
mod tests {
    fn now() -> std::time::SystemTime {
        std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(fresher_testing::FIXTURE_NOW)
    }

    const CASES: &str = r#"
feature = "trial"

[[case]]
name = "a look-alike is never offered"
kind = "negative"
[[case.dir]]
path = "home/work/Sample app cache2"
[[case.file]]
path = "home/work/Sample app cache2/look-alike.bin"
[[case.file]]
path = "home/other.bin"

[[case]]
name = "a cache goes to the Trash"
kind = "positive"
[[case.file]]
path = "home/work/Sample app cache/blob.bin"
[case.expect]
item = "home/work/Sample app cache"
category = "trial.caches"
danger = "safe"
after-cleanup = "in-trash"

[[case]]
name = "a busy cache is skipped"
kind = "positive"
[[case.file]]
path = "home/busy/Sample app cache/blob.bin"
[case.expect]
item = "home/busy/Sample app cache"
category = "trial.caches"
danger = "low"
after-cleanup = "skipped"
reason = "in-use"
"#;

    mod negative {
        use std::path::Path;

        use super::CASES;
        use crate::CaseFile;
        use crate::expected::checklist;

        #[test]
        fn a_high_positive_of_a_withheld_file_has_no_shown_while_offered_line() {
            let cases = CASES.replace("feature = \"trial\"\n", "feature = \"trial\"\nhigh = \"withheld\"\n");
            let cases = cases.replace("danger = \"safe\"", "danger = \"high\"");

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            assert!(text.contains("offered in *trial.caches* (High)"), "{text}");
            assert!(!text.contains("Shown in the app only while"), "{text}");
        }

        #[test]
        fn a_file_without_a_system_header_names_no_holder() {
            let text = checklist(&[CaseFile::parse(CASES).unwrap()], &[], Path::new("/sandbox"), super::now());

            assert!(!text.contains("The sandbox's Mac holds"), "{text}");
        }

        #[test]
        fn a_sandbox_of_one_case_file_has_no_shared_world_warning() {
            let cases = CASES.replacen("kind = \"negative\"\n", "kind = \"negative\"\nspotlight = \"off\"\n", 1);

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            assert!(!text.contains("share this sandbox's one world"), "{text}");
        }

        #[test]
        fn several_case_files_that_set_no_world_have_no_shared_world_warning() {
            let other = CASES.replace("feature = \"trial\"", "feature = \"other\"");
            let files = [CaseFile::parse(CASES).unwrap(), CaseFile::parse(&other).unwrap()];

            let text = checklist(&files, &[], Path::new("/sandbox"), super::now());

            assert!(!text.contains("share this sandbox's one world"), "{text}");
        }

        #[test]
        fn a_negative_names_only_its_top_paths() {
            let text = checklist(&[CaseFile::parse(CASES).unwrap()], &[], Path::new("/sandbox"), super::now());

            assert!(text.contains(
                "never offered: `home/work/Sample app cache2`, `home/other.bin`; still there after the cleanup."
            ));
            assert!(!text.contains("look-alike.bin"));
        }

        #[test]
        fn a_case_without_a_largest_table_says_nothing_of_largest() {
            let text = checklist(&[CaseFile::parse(CASES).unwrap()], &[], Path::new("/sandbox"), super::now());

            assert!(!text.contains("Largest"), "{text}");
        }

        #[test]
        fn without_the_dictionary_the_kind_and_the_reason_are_named_by_their_keys() {
            let cases = "feature = \"large-files\"\n[[case]]\nname = \"a\"\nkind = \"negative\"\n[[case.file]]\n\
                         path = \"home/Movies/b.txt\"\n[case.largest]\nshown = \"withheld\"\nat = \"home/Movies\"\n\
                         withheld = \"standard-folder\"\n";
            let parsed = CaseFile::parse(cases).unwrap();

            let sentence = crate::expected::largest_sentence(parsed.cases()[0].largest().unwrap(), None);

            assert_eq!(
                sentence,
                "On Largest → Browse, `home/Movies` shows the note: core.largest.withheld.standard-folder."
            );
        }

        #[test]
        fn a_negative_of_a_file_with_a_module_names_the_module() {
            let cases = CASES.replace("feature = \"trial\"\n", "feature = \"trial\"\nmodule = \"trial\"\n");

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            assert!(text.contains(
                "never offered by `trial`: `home/work/Sample app cache2`, `home/other.bin`; still there after the cleanup."
            ));
        }
    }

    mod positive {
        use std::path::Path;

        use fresher_core::{SkipCode, Timestamp};
        use serde::Deserialize;

        use crate::expected::day;

        #[derive(Deserialize)]
        struct Reason {
            reason: SkipCode,
        }

        #[test]
        fn the_checklist_names_what_grew() {
            const EARLIER: &str = "[earlier]\nage = \"8d\"\nmacos = \"27.1\"\n\n[[case]]\nname = \"a look-alike";
            const GREW: &str = "path = \"home/other.bin\"\n\
                [[case.grew]]\nkind = \"app\"\nname = \"Recorder\"\nshown = true\n\
                [[case.grew]]\nkind = \"folder\"\nname = \"Interviews\"\nshown = false\n\
                [[case.grew]]\nkind = \"category\"\nname = \"trial.caches\"\nshown = true\n";
            let cases =
                CASES.replace("[[case]]\nname = \"a look-alike", EARLIER).replace("path = \"home/other.bin\"\n", GREW);
            let file = CaseFile::parse(&cases).unwrap();

            let text = checklist(&[file], &[], Path::new("/box"), super::now());

            for line in [
                "The sandbox already has a scan of Dec 24, 2025, on macOS 27.1, in its history",
                "  - Clean up, What grew since Dec 24, 2025: Recorder is listed.\n",
                "  - Clean up, What grew since Dec 24, 2025: Interviews is not listed.\n",
                "  - On Clean up, the tile of 'trial.caches' says it grew since Dec 24, 2025.\n",
            ] {
                assert!(text.contains(line), "{line}\n{text}");
            }
        }

        #[test]
        fn the_checklist_names_what_changed() {
            const EARLIER: &str = "[[earlier]]\nage = \"40d\"\nmacos = \"15.3\"\nused_less = 6000000000\n\
                [[earlier]]\nage = \"24d\"\nmacos = \"15.4\"\nused_less = 4000000000\n\
                [[earlier]]\nage = \"12d\"\nused_less = 3000000000\npartial = true\n\
                [[earlier]]\nage = \"3d\"\nused_less = 1000000000\n\n[[case]]\nname = \"a look-alike";
            const CHANGED: &str = "path = \"home/other.bin\"\n\
                [[case.changed]]\nkind = \"folder\"\nname = \"Recordings\"\ndirection = \"grew\"\nshown = true\n\
                [[case.changed]]\nkind = \"folder\"\nname = \"Archive\"\ndirection = \"shrank\"\nshown = true\n\
                [[case.changed]]\nkind = \"folder\"\nname = \"Drafts\"\ndirection = \"grew\"\nshown = false\n";
            let cases = CASES
                .replace("[[case]]\nname = \"a look-alike", EARLIER)
                .replace("path = \"home/other.bin\"\n", CHANGED);
            let file = CaseFile::parse(&cases).unwrap();
            let case = file.cases().iter().find(|case| !case.changed().is_empty()).unwrap().name().to_owned();

            let text = checklist(&[file], &[], Path::new("/box"), super::now());

            let from = "  - History, Compare two scans, from Nov 22, 2025 to the scan you make:";
            for line in [
                "The sandbox already has 4 scans in its history, of Nov 22, 2025, Dec 8, 2025, Dec 20, 2025 (not read \
                 in full) and Dec 29, 2025",
                "Disk over time shows 5 dots, a dashed line between the first two and the mark macOS 15.4.\n",
                &format!("{from} Recordings grew.\n"),
                &format!("{from} Archive shrank.\n"),
                &format!("{from} Drafts is not listed: {case}.\n"),
            ] {
                assert!(text.contains(line), "{line}\n{text}");
            }
            assert!(!text.contains("Clean up says what grew"), "{text}");
        }

        #[test]
        fn the_checklist_names_what_must_be_found() {
            const EARLIER: &str = "[[earlier]]\nage = \"40d\"\n[[earlier]]\nage = \"24d\"\n\
                [[earlier]]\nage = \"12d\"\n[[earlier]]\nage = \"3d\"\n\
                [[cleaned]]\nage = \"20d\"\ncategory = \"trial.caches\"\nbytes = 2000000000\n\
                [[cleaned]]\nage = \"6d\"\ncategory = \"trial.caches\"\nbytes = 1000000\n\n\
                [[case]]\nname = \"a look-alike";
            const FOUND: &str = "path = \"home/other.bin\"\n\
                [[case.found]]\nkind = \"folder\"\nname = \"Renders\"\npattern = \"keeps-growing\"\nshown = true\n\
                [[case.found]]\nkind = \"category\"\nname = \"trial.caches\"\npattern = \"came-back\"\nshown = true\n\
                [[case.found]]\nkind = \"folder\"\nname = \"Drafts\"\npattern = \"keeps-growing\"\nshown = false\n\
                [[case.found]]\nkind = \"app\"\nname = \"Recorder\"\npattern = \"came-back\"\nshown = false\n";
            let cases =
                CASES.replace("[[case]]\nname = \"a look-alike", EARLIER).replace("path = \"home/other.bin\"\n", FOUND);
            let file = CaseFile::parse(&cases).unwrap();
            let case = file.cases().iter().find(|case| !case.found().is_empty()).unwrap().name().to_owned();

            let text = checklist(&[file], &[], Path::new("/box"), super::now());

            let found = "  - History, Look at what keeps growing:";
            for line in [
                "The sandbox already has 4 scans in its history",
                "Its cleanup journal already holds 2 cleanups, of Dec 12, 2025 and Dec 26, 2025: History, Cleanups \
                 lists them; their item is not in the Trash, so it cannot be put back.\n",
                &format!("{found} Renders keeps growing.\n"),
                &format!("{found} trial.caches: growing again after a cleanup.\n"),
                &format!("{found} Drafts is not listed as growing at each scan: {case}.\n"),
                &format!("{found} Recorder is not listed as growing again after a cleanup: {case}.\n"),
            ] {
                assert!(text.contains(line), "{line}\n{text}");
            }
        }

        #[test]
        fn one_cleanup_is_named_alone_and_none_is_not_named() {
            const EARLIER: &str = "[[earlier]]\nage = \"40d\"\n[[earlier]]\nage = \"3d\"\n\
                [[cleaned]]\nage = \"20d\"\ncategory = \"trial.caches\"\nbytes = 2000000000\n\n[[case]]\n\
                name = \"a look-alike";
            let one = CASES.replace("[[case]]\nname = \"a look-alike", EARLIER);
            let none = CASES.replace("[[case]]\nname = \"a look-alike", &EARLIER.replace("[[cleaned]]", "[[x]]"));
            let none = none.replace("[[x]]\nage = \"20d\"\ncategory = \"trial.caches\"\nbytes = 2000000000\n", "");

            let one = checklist(&[CaseFile::parse(&one).unwrap()], &[], Path::new("/box"), super::now());
            let none = checklist(&[CaseFile::parse(&none).unwrap()], &[], Path::new("/box"), super::now());

            assert!(
                one.contains(
                    "Its cleanup journal already holds 1 cleanup, of Dec 12, 2025: History, Cleanups lists it; its \
                     item is not in the Trash, so it cannot be put back.\n"
                ),
                "{one}"
            );
            assert!(!none.contains("cleanup journal"), "{none}");
        }

        #[test]
        fn a_day_is_written_as_the_app_writes_it() {
            for (seconds, written) in [
                (0, "Jan 1, 1970"),
                (951_782_400, "Feb 29, 2000"),
                (951_868_800, "Mar 1, 2000"),
                (1_767_225_599, "Dec 31, 2025"),
                (1_796_515_200, "Dec 6, 2026"),
            ] {
                assert_eq!(day(Timestamp::from_secs(seconds)), written);
            }
        }

        // The names in the checklist are the names a case file's `reason` takes.
        #[test]
        fn every_skip_code_name_reads_back_as_its_code() {
            for code in [
                SkipCode::NotInSandbox,
                SkipCode::OutsideRoots,
                SkipCode::Protected,
                SkipCode::WholeFolder,
                SkipCode::Ignored,
                SkipCode::ThroughLink,
                SkipCode::Vanished,
                SkipCode::OtherVolume,
                SkipCode::Replaced,
                SkipCode::KindChanged,
                SkipCode::NotRemovable,
                SkipCode::MissingCapability,
                SkipCode::InUse,
                SkipCode::Grown,
                SkipCode::Changed,
                SkipCode::NoTrash,
                SkipCode::Covered,
                SkipCode::NotTheSubject,
                SkipCode::ForcedTool,
                SkipCode::DryRun,
                SkipCode::CheckFailed,
            ] {
                let text = format!("reason = \"{}\"", crate::expected::code_name(code));
                assert_eq!(toml::from_str::<Reason>(&text).unwrap().reason, code);
            }
        }

        use super::CASES;
        use crate::CaseFile;
        use crate::expected::checklist;

        #[test]
        fn a_stated_fact_is_named_under_its_case() {
            let cases = CASES.replace(
                "path = \"home/other.bin\"\n",
                "path = \"home/other.bin\"\nowner = \"system\"\nage = \"60d\"\nchanged = \"30d\"\n\
                 [[case.file]]\npath = \"private/tmp/sock\"\nkind = \"socket\"\nflags = [\"no-unlink\", \"user-lock\"]\n\
                 accessed = \"-2h\"\n[[case.dir]]\npath = \"private/tmp/theirs\"\nowner = \"other-user\"\nage = \"1d\"\nchanged = \"90s\"\n\
                 [[case.file]]\npath = \"home/big.bin\"\nsize = 2147483648\nallocated = 2147483648\n",
            );

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            for line in [
                "  - `private/tmp/theirs` stated: owned by another user, changed 90 seconds ago.",
                "  - `home/other.bin` stated: owned by the system, changed 30 days ago.",
                "  - `private/tmp/sock` stated: a socket, locked, not removable, last read in 2 hours.",
                "  - `home/big.bin` stated: taking 2 GiB on disk.",
            ] {
                assert!(text.lines().any(|found| found == line), "{line}\n{text}");
            }
        }

        #[test]
        fn the_checklist_says_where_the_map_shows_it() {
            let cases = CASES
                .replace(
                    "path = \"home/other.bin\"\n",
                    "path = \"home/other.bin\"\n[case.map]\npart = \"your-folders\"\nat = \"home/work\"\n",
                )
                .replace(
                    "after-cleanup = \"in-trash\"\n",
                    "after-cleanup = \"in-trash\"\n[case.map]\npart = \"explained\"\n",
                );

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            let lines: Vec<&str> =
                text.lines().filter(|line| line.starts_with("- [ ] ") || line.starts_with("  - ")).collect();
            assert_eq!(lines.len(), 5, "{text}");
            assert!(lines[0].starts_with("- [ ] **a look-alike is never offered**"));
            assert_eq!(
                lines[1],
                "  - on the overview, by place: `home/work` is in *Your folders*, nothing of it explained."
            );
            assert!(lines[2].starts_with("- [ ] **a cache goes to the Trash**"));
            assert_eq!(lines[3], "  - on the overview, by place: `home/work/Sample app cache` is explained.");
            assert!(lines[4].starts_with("- [ ] **a busy cache is skipped**"));
        }

        #[test]
        fn the_checklist_says_what_largest_shows() {
            let cases = format!(
                "feature = \"large-files\"\n{}{}{}{}",
                "[[case]]\nname = \"a\"\nkind = \"negative\"\n[[case.file]]\npath = \"home/Library/a.bin\"\n\
                 [case.largest]\nshown = \"absent\"\n",
                "[[case]]\nname = \"b\"\nkind = \"negative\"\n[[case.file]]\npath = \"home/Movies/b.txt\"\n\
                 [case.largest]\nshown = \"withheld\"\nat = \"home/Movies\"\nwithheld = \"standard-folder\"\n",
                "[[case]]\nname = \"c\"\nkind = \"negative\"\n[[case.file]]\npath = \"home/Documents/c.iso\"\n\
                 [case.largest]\nshown = \"not-seen\"\nat = \"home/Documents\"\n",
                "[[case]]\nname = \"d\"\nkind = \"positive\"\n[[case.file]]\npath = \"home/A/Photos.zip\"\n\
                 [case.expect]\nitem = \"home/A/Photos.zip\"\ncategory = \"core.own-file\"\ndanger = \"high\"\n\
                 after-cleanup = \"in-trash\"\n[case.largest]\nshown = \"offered\"\nkind = \"archive\"\n\
                 unpacked = \"Photos\"\n[[case]]\nname = \"e\"\nkind = \"positive\"\n[[case.file]]\n\
                 path = \"home/B/x.bin\"\n[case.expect]\nitem = \"home/B\"\ncategory = \"core.own-file\"\n\
                 danger = \"high\"\nafter-cleanup = \"in-trash\"\n[case.largest]\nshown = \"offered\"\nat = \"home/B\"\n",
            );

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            let lines: Vec<&str> = text.lines().filter(|line| line.starts_with("  - ")).collect();
            assert_eq!(
                lines,
                [
                    "  - On Largest, nothing at or below `home/Library/a.bin` is listed.",
                    "  - On Largest → Browse, `home/Movies` shows the note: A standard folder of your Mac. Open it to \
                     choose what is inside.",
                    "  - On Largest, nothing in `home/Documents` is listed, and the notice above the list says Fresher \
                     did not look there and how to allow it.",
                    "  - Shown in the app only while the build offers High (`flags.toml`, `high`).",
                    "  - On Largest, `home/A/Photos.zip` is listed as *Archive* and can be chosen. It names `Photos` \
                     beside it.",
                    "  - Shown in the app only while the build offers High (`flags.toml`, `high`).",
                    "  - On Largest, `home/B` is listed and can be chosen.",
                ]
            );
        }

        #[test]
        fn the_checklist_says_what_the_folders_list_shows() {
            let case = |name: &str, kind: &str, at: &str, shown: &str| {
                format!(
                    "[[case]]\nname = \"{name}\"\nkind = \"{kind}\"\n[[case.file]]\npath = \"{at}/f.bin\"\n\
                     [case.largest]\nshown = \"{shown}\"\nat = \"{at}\"\n"
                )
            };
            let cases = format!(
                "feature = \"largest-folders\"\n{}{}{}",
                case("a", "negative", "home/Code", "unlisted"),
                case("b", "negative", "home/Archive", "listed"),
                case("c", "negative", "home/Code/old-app", "listed")
                    .replace("shown = \"listed\"", "shown = \"listed\"\nproject = true"),
            );

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            let lines: Vec<&str> = text.lines().filter(|line| line.starts_with("  - ")).collect();
            assert_eq!(
                lines,
                [
                    "  - Largest, Folders: `~/Code` is not listed.",
                    "  - Largest, Folders: `~/Archive` is listed.",
                    "  - Largest, Folders: `~/Code/old-app` is listed (a project).",
                ]
            );
        }

        #[test]
        fn the_checklist_says_what_the_apps_screen_shows_and_the_uninstall_does() {
            let app = |path: &str, id: &str, name: &str, extra: &str| {
                format!("[[case.app]]\npath = \"{path}\"\nbundle-id = \"{id}\"\nname = \"{name}\"\n{extra}")
            };
            let brewed =
                app("Applications/Brewed.app", "com.example.Brewed", "Brewed", "installed-by = \"homebrew:brewed\"\n");
            let keeper = app("Applications/Keeper.app", "com.example.Keeper", "Keeper", "last-used = \"240d\"\n");
            let cases = [
                "feature = \"uninstall\"\nmodule = \"trial\"\n".to_owned(),
                format!(
                    "[[case]]\nname = \"a\"\nkind = \"negative\"\n{}[case.uninstall]\n\
                     app = \"Applications/Notes.app\"\nlisted = false\n",
                    app("Applications/Notes.app", "com.apple.Notes", "Notes", "")
                ),
                format!(
                    "[[case]]\nname = \"b\"\nkind = \"negative\"\n{brewed}[case.uninstall]\n\
                     app = \"Applications/Brewed.app\"\noffered = false\nreason = \"installed-by\"\n"
                ),
                format!(
                    "[[case]]\nname = \"c\"\nkind = \"positive\"\n{keeper}[[case.file]]\n\
                     path = \"home/Library/Caches/com.example.Keeper/a.bin\"\n[[case.file]]\n\
                     path = \"home/Library/Preferences/com.example.Keeper.plist\"\n[case.uninstall]\n\
                     app = \"Applications/Keeper.app\"\nchoice = \"keep-data\"\n\
                     trashed = [\"Applications/Keeper.app\", \"home/Library/Caches/com.example.Keeper\"]\n\
                     kept = [\"home/Library/Preferences/com.example.Keeper.plist\"]\n"
                ),
                format!(
                    "[[case]]\nname = \"d\"\nkind = \"positive\"\n{}[case.uninstall]\n\
                     app = \"Applications/Purger.app\"\nchoice = \"everything\"\ntrashed = [\"Applications/Purger.app\"]\n",
                    app("Applications/Purger.app", "com.example.Purger", "Purger", "")
                ),
            ]
            .concat();

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            let lines: Vec<&str> = text.lines().filter(|line| line.starts_with("  - Apps")).collect();
            assert_eq!(
                lines,
                [
                    "  - Apps: `Notes` is not listed.",
                    "  - Apps: `Brewed` is shown and not offered: Homebrew installed this app. Uninstall it with \
                     Homebrew, so it stays in step.",
                    "  - Apps: uninstall `Keeper` with \"Remove the app, keep its settings and data\": these go to the \
                     Trash: `Applications/Keeper.app`, `home/Library/Caches/com.example.Keeper`; these stay: \
                     `home/Library/Preferences/com.example.Keeper.plist`. Then Cleanups → put back: all of them are back.",
                    "  - Apps: uninstall `Purger` with \"Remove the app and everything it left\": these go to the Trash: \
                     `Applications/Purger.app`; these stay: nothing. Then Cleanups → put back: all of them are back.",
                ]
            );
            assert!(text.contains("**c**: uninstalled on the Apps screen: `Applications/Keeper.app`."), "{text}");
            assert!(
                text.contains("  - `Applications/Brewed.app` stated: installed by Homebrew as `brewed`."),
                "{text}"
            );
            assert!(text.contains("  - `Applications/Keeper.app` stated: last used 240 days ago."), "{text}");
        }

        #[test]
        fn the_checklist_says_an_older_copy_s_row_its_one_choice_and_the_refused_one() {
            let cases = "feature = \"uninstall\"\nmodule = \"trial\"\n[[case]]\nname = \"t\"\nkind = \"positive\"\n\
                         [[case.app]]\npath = \"Applications/Twin.app\"\nbundle-id = \"com.example.Twin\"\n\
                         name = \"Twin\"\nversion = \"1.1\"\n[[case.app]]\npath = \"home/Applications/Twin.app\"\n\
                         bundle-id = \"com.example.Twin\"\nname = \"Twin\"\nversion = \"1.0\"\n[case.uninstall]\n\
                         app = \"home/Applications/Twin.app\"\nchoice = \"keep-data\"\n\
                         trashed = [\"home/Applications/Twin.app\"]\nsize = 4096\nsummary = \"older-copy\"\n\
                         refused = \"everything\"\n";

            let text = checklist(&[CaseFile::parse(cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            let lines: Vec<&str> = text.lines().filter(|line| line.starts_with("  - Apps")).collect();
            assert_eq!(
                lines,
                [
                    "  - Apps: the row of `Twin` (`home/Applications/Twin.app`) says \"An older copy of Twin 1.0. Its \
                     settings are shared and stay.\" and takes 4096 bytes on disk.",
                    "  - Apps: uninstall `Twin` with \"Remove this copy\": these go to the Trash: \
                     `home/Applications/Twin.app`; these stay: nothing. Then Cleanups → put back: all of them are back. \
                     \"Remove the app and everything it left\" is not offered, and its plan is refused.",
                ]
            );
        }

        #[test]
        fn several_case_files_warn_and_name_the_ones_whose_world_joins_the_others() {
            let quiet = CASES.replace("feature = \"trial\"", "feature = \"quiet\"");
            let loud = CASES.replace("feature = \"trial\"", "feature = \"loud\"").replacen(
                "kind = \"negative\"\n",
                "kind = \"negative\"\nspotlight = \"off\"\n",
                1,
            );
            let files = [CaseFile::parse(&quiet).unwrap(), CaseFile::parse(&loud).unwrap()];

            let text = checklist(&files, &[], Path::new("/sandbox"), super::now());

            assert!(text.contains("**Several case files share this sandbox's one world.**"), "{text}");
            assert!(text.contains("a feature's own sandbox: `npm run sandbox -- <name>`"), "{text}");
            assert!(text.contains("Files whose world joins the others': `loud`.\n"), "{text}");
            assert!(text.find("share this sandbox").unwrap() < text.find("## quiet").unwrap(), "{text}");
        }

        #[test]
        fn the_checklist_lists_a_cases_apps() {
            let cases = CASES.replace(
                "path = \"home/other.bin\"\n",
                "path = \"home/other.bin\"\n[[case.app]]\npath = \"Applications/WebStorm.app\"\n\
                 bundle-id = \"com.jetbrains.WebStorm\"\nname = \"WebStorm\"\nversion = \"2025.3.1\"\n\
                 running = true\n[[case.app]]\npath = \"Applications/Plain.app\"\nbundle-id = \"com.example.Plain\"\n\
                 name = \"Plain\"\n[[case.running]]\nname = \"CLion\"\nbundle-ids = [\"com.jetbrains.CLion\"]\n",
            );

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            let lines: Vec<&str> = text.lines().filter(|line| line.starts_with("  - ")).collect();
            assert_eq!(
                lines,
                [
                    "  - Installed: WebStorm 2025.3.1 (open).",
                    "  - Installed: Plain.",
                    "  - Open, not installed: CLion."
                ]
            );
        }

        #[test]
        fn the_checklist_lists_a_cases_processes() {
            let cases = CASES.replace(
                "path = \"home/other.bin\"\n",
                "path = \"home/other.bin\"\n[[case.process]]\nname = \"claude.exe\"\npid = 4242\n\
                 folder = \"home/work/shop\"\n[[case.process]]\nname = \"codex\"\nother-user = true\n",
            );

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            let lines: Vec<&str> = text.lines().filter(|line| line.starts_with("  - Processes")).collect();
            assert_eq!(
                lines,
                ["  - Processes: claude.exe (pid 4242) in home/work/shop.", "  - Processes: codex of another user."]
            );
        }

        #[test]
        fn the_checklist_names_the_apps_spotlight_finds_elsewhere_and_spotlight_off() {
            let cases = CASES
                .replace(
                    "path = \"home/other.bin\"\n",
                    "path = \"home/other.bin\"\n[[case.elsewhere]]\nname = \"Far\"\nbundle-id = \"com.example.Far\"\n",
                )
                .replace("kind = \"negative\"\n", "kind = \"negative\"\nspotlight = \"off\"\n");

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            let lines: Vec<&str> = text.lines().filter(|line| line.starts_with("  - ")).collect();
            assert_eq!(
                lines,
                [
                    "  - Found by Spotlight outside the apps folders: Far.",
                    "  - Spotlight is off: it cannot be asked in this sandbox, for every case file in it."
                ]
            );
        }

        #[test]
        fn the_checklist_says_what_the_guarded_folders_allow() {
            let access = "access = { downloads = \"granted\", desktop = \"denied\", documents = \"not-asked\" }\n";
            let cases = CASES.replacen("kind = \"negative\"\n", &format!("kind = \"negative\"\n{access}"), 1);

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            let lines: Vec<&str> = text.lines().filter(|line| line.starts_with("  - ")).collect();
            assert_eq!(
                lines,
                [
                    "  - The sandbox refuses Desktop.",
                    "  - The sandbox has not been asked for Documents: turn its switch on in Settings → Permissions \
                     first, and the sandbox allows it.",
                    "  - The sandbox allows Downloads; it is read once its switch in Settings → Permissions is on.",
                ]
            );
        }

        #[test]
        fn an_expected_insight_writes_its_line() {
            let insights = "[[case.insight]]\nidentity = \"orbstack\"\nfigures = 3\nparts = 4\ncommands = 3\n\
                            [[case.insight]]\nidentity = \"docker-desktop\"\nfigures = 2\nparts = 0\ncommands = 0\n";
            let cases = CASES.replace("path = \"home/other.bin\"\n", &format!("path = \"home/other.bin\"\n{insights}"));

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            let lines: Vec<&str> = text.lines().filter(|line| line.starts_with("  - ")).collect();
            assert_eq!(
                lines,
                [
                    "  - On Suggestions, the card «orbstack» shows 3 numbers; its Details lists 4 parts, 3 with a \
                     command to copy. Copy puts the command on the clipboard. Nothing of it can be selected.",
                    "  - On Suggestions, the card «docker-desktop» shows 2 numbers; its Details lists no part. Nothing \
                     of it can be selected.",
                ]
            );
        }

        #[test]
        fn the_checklist_names_other_apps_data() {
            let access = "access = { other-apps-data = \"denied\" }\n";
            let cases = CASES.replacen("kind = \"negative\"\n", &format!("kind = \"negative\"\n{access}"), 1);

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            assert!(text.lines().any(|line| line == "  - The sandbox refuses other apps' data."), "{text}");
        }

        #[test]
        fn the_checklist_names_the_macos_version_and_the_receipts() {
            let installs = "macos = \"15.4\"\n";
            let cases = CASES.replacen("kind = \"negative\"\n", &format!("kind = \"negative\"\n{installs}"), 1);
            let cases = format!("{cases}[[case.receipt]]\npackage = \"Tool-3.1.pkg\"\ninstalled = \"10d\"\n");

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            let lines: Vec<&str> = text.lines().filter(|line| line.starts_with("  - ")).collect();
            assert!(lines.contains(&"  - The sandbox runs macOS 15.4."), "{lines:?}");
            assert!(
                lines.contains(&"  - Installer receipt: Tool-3.1.pkg, installed 10d before the sandbox was made."),
                "{lines:?}"
            );
        }

        #[test]
        fn the_checklist_says_what_is_left_out() {
            let cases = CASES.replace(
                "path = \"home/other.bin\"\n",
                "path = \"home/other.bin\"\n[[case.left-out]]\ncategory = \"trial.caches\"\n\
                 reason = \"trial.error.failed\"\nitems = 2\n",
            );

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            let lines: Vec<&str> = text.lines().filter(|line| line.starts_with("  - ")).collect();
            assert_eq!(lines, ["  - Under 'trial.caches', 2 left out: trial.error.failed."]);
        }

        #[test]
        fn the_checklist_says_what_is_held_back() {
            let cases = CASES.replace(
                "path = \"home/other.bin\"\n",
                "path = \"home/other.bin\"\n[[case.held]]\ncategory = \"trial.caches\"\nitems = 2\n",
            );

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            let lines: Vec<&str> = text.lines().filter(|line| line.starts_with("  - ")).collect();
            assert_eq!(
                lines,
                ["  - On Suggestions, tab «Held back», a row with a checkbox, never ticked for you (2 under \
                     'trial.caches'): tick it, and Review asks the High tick before it goes."]
            );
        }

        #[test]
        fn a_stated_line_says_whether_it_is_folded_small_or_not_shown() {
            let left_out = |line: &str| {
                format!(
                    "[[case.left-out]]\ncategory = \"trial.caches\"\nreason = \"trial.error.{line}\"\nitems = 1\n\
                     kind = \"recent\"\nline = \"{line}\"\n"
                )
            };
            let held = "[[case.held]]\ncategory = \"trial.caches\"\nitems = 2\nline = \"folded\"\n\
                        [[case.held]]\ncategory = \"trial.logs\"\nitems = 1\nline = \"small\"\n";
            let all: String = ["in-view", "folded", "small", "hidden"].map(left_out).concat() + held;
            let cases = CASES.replace("path = \"home/other.bin\"\n", &format!("path = \"home/other.bin\"\n{all}"));

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            let lines: Vec<&str> = text.lines().filter(|line| line.starts_with("  - ")).collect();
            assert_eq!(
                lines,
                [
                    "  - On Suggestions, tab «Held back», a line without a checkbox: trial.error.in-view (1 under \
                     'trial.caches'); a scan after enough days offers it.",
                    "  - On Suggestions, tab «Held back», behind «Show … more», a line without a checkbox: \
                     trial.error.folded (1 under 'trial.caches'); a scan after enough days offers it.",
                    "  - Not listed on Suggestions, only counted at the end of «Held back», since it is small: \
                     trial.error.small (1 under 'trial.caches').",
                    "  - Not on Suggestions, since it takes nothing on the disk: trial.error.hidden (1 under \
                     'trial.caches').",
                    "  - On Suggestions, tab «Held back», behind «Show … more», a row with a checkbox, never ticked for \
                     you (2 under 'trial.caches'): tick it, and Review asks the High tick before it goes.",
                    "  - Not listed on Suggestions, only counted at the end of «Held back», since it is small (1 under \
                     'trial.logs').",
                ]
            );
        }

        #[test]
        fn a_stated_kind_says_which_section_shows_the_left_out() {
            let left_out = |kind: &str| {
                format!(
                    "[[case.left-out]]\ncategory = \"trial.caches\"\nreason = \"trial.error.{kind}\"\nitems = 1\n\
                     kind = \"{kind}\"\n"
                )
            };
            let all: String = ["kept", "recent", "needs-step", "needs-administrator", "locked"].map(left_out).concat();
            let cases = CASES.replace("path = \"home/other.bin\"\n", &format!("path = \"home/other.bin\"\n{all}"));

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            let lines: Vec<&str> = text.lines().filter(|line| line.starts_with("  - ")).collect();
            assert_eq!(
                lines,
                [
                    "  - Under 'trial.caches', 1 kept: trial.error.kept; shown on neither Clean up nor Suggestions.",
                    "  - On Suggestions, tab «Held back», a line without a checkbox: trial.error.recent (1 \
                     under 'trial.caches'); a scan after enough days offers it.",
                    "  - On Suggestions, tab «Needs a step», a tile titled `trial.error.needs-step.step` \
                     with the size it frees (1 under 'trial.caches', no checkbox): take the step, scan again, and it \
                     is offered.",
                    "  - On Suggestions, tab «Only you», a line without a checkbox: \
                     trial.error.needs-administrator (1 under 'trial.caches').",
                    "  - On Suggestions, tab «Only you», a line without a checkbox: trial.error.locked (1 \
                     under 'trial.caches').",
                ]
            );
        }

        #[test]
        fn a_step_tile_is_named_by_its_modules_english_title() {
            let left_out = "[[case.left-out]]\ncategory = \"app-caches.library-caches\"\n\
                            reason = \"app-caches.left-out.app-open\"\nitems = 1\nkind = \"needs-step\"\n";
            let cases = CASES.replace("path = \"home/other.bin\"\n", &format!("path = \"home/other.bin\"\n{left_out}"));

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            let lines: Vec<&str> = text.lines().filter(|line| line.starts_with("  - ")).collect();
            assert_eq!(
                lines,
                ["  - On Suggestions, tab «Needs a step», a tile titled «Quit {subject} to free {size}» with \
                  the size it frees (1 under 'app-caches.library-caches', no checkbox): take the step, scan again, \
                  and it is offered."]
            );
        }

        #[test]
        fn an_insight_of_two_figures_shows_numbers() {
            let insight = "[[case.insight]]\nidentity = \"orbstack\"\nfigures = 2\nparts = 0\ncommands = 0\n";
            let cases = CASES.replace("path = \"home/other.bin\"\n", &format!("path = \"home/other.bin\"\n{insight}"));

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            assert!(text.contains("the card «orbstack» shows 2 numbers;"), "{text}");
        }

        #[test]
        fn a_stated_section_names_the_insights_section() {
            let insights = "[[case.insight]]\nidentity = \"orbstack\"\nfigures = 1\nparts = 0\ncommands = 0\n\
                            section = \"tool\"\n[[case.insight]]\nidentity = \"mail\"\nfigures = 1\nparts = 0\n\
                            commands = 0\nsection = \"holder\"\n";
            let cases = CASES.replace("path = \"home/other.bin\"\n", &format!("path = \"home/other.bin\"\n{insights}"));

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            let lines: Vec<&str> = text.lines().filter(|line| line.starts_with("  - ")).collect();
            assert_eq!(
                lines,
                [
                    "  - On Suggestions, tab «Your tools», the card «orbstack» shows 1 number; its Details lists no \
                     part. Nothing of it can be selected.",
                    "  - On Suggestions, tab «Your data», with where to free it, the card «mail» shows \
                     1 number; its Details lists no part. Nothing of it can be selected.",
                ]
            );
        }

        #[test]
        fn the_header_names_the_systems_holders() {
            let system = "feature = \"trial\"\n[system]\nswap = 2147483648\nupdate = 3221225472\n";
            let cases = CASES.replacen("feature = \"trial\"\n", system, 1);

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            assert!(
                text.contains(
                    "The sandbox's Mac holds 2 GiB of swap in use (`swap`) and a macOS update of 3 GiB waiting \
                     (`pending-update`): after a scan, Suggestions shows each on the tab «Your data», with where to \
                     free it; nothing of them can be selected."
                ),
                "{text}"
            );
        }

        #[test]
        fn a_high_positive_says_when_it_is_shown_in_the_app() {
            let cases = CASES.replace("danger = \"safe\"", "danger = \"high\"");

            let text = checklist(&[CaseFile::parse(&cases).unwrap()], &[], Path::new("/sandbox"), super::now());

            assert!(
                text.contains(
                    "`home/work/Sample app cache`; in the sandbox's Trash after the cleanup.\n  - Shown in the app \
                     only while the build offers High (`flags.toml`, `high`).\n"
                ),
                "{text}"
            );
            assert_eq!(text.matches("Shown in the app only while").count(), 1, "{text}");
        }

        #[test]
        fn the_checklist_lists_every_case_negatives_first() {
            let text =
                checklist(&[CaseFile::parse(CASES).unwrap()], &[], Path::new("/tmp/sandbox/trial"), super::now());

            let lines: Vec<&str> = text.lines().filter(|line| line.starts_with("- [ ] ")).collect();
            assert_eq!(
                lines,
                [
                    "- [ ] **a look-alike is never offered**: never offered: `home/work/Sample app cache2`, \
                 `home/other.bin`; still there after the cleanup.",
                    "- [ ] **a cache goes to the Trash**: offered in *trial.caches* (Safe): \
                 `home/work/Sample app cache`; in the sandbox's Trash after the cleanup.",
                    "- [ ] **a busy cache is skipped**: offered in *trial.caches* (Low): \
                 `home/busy/Sample app cache`; skipped by the cleanup (`in-use`), still there.",
                ]
            );
            assert!(text.contains("From `fixtures/sandboxes/trial.toml`."));
            assert!(text.ends_with("```sh\nnpm run dev:sandbox -- /tmp/sandbox/trial\n```\n"));
        }

        #[test]
        fn the_header_says_the_first_cleanup_asks_for_the_agreement() {
            let text =
                checklist(&[CaseFile::parse(CASES).unwrap()], &[], Path::new("/tmp/sandbox/trial"), super::now());

            let paragraphs: Vec<&str> = text.split("\n\n").take(3).collect();
            assert_eq!(
                paragraphs[2],
                "Before the first cleanup, a fresh sandbox asks you to accept the short agreement: Not now starts \
                 nothing; I understand goes on to the confirmation."
            );
            assert!(!paragraphs[2].starts_with("- [ ]"));
        }

        #[test]
        fn the_header_says_a_fresh_sandbox_opens_on_the_first_run_screen() {
            let text =
                checklist(&[CaseFile::parse(CASES).unwrap()], &[], Path::new("/tmp/sandbox/trial"), super::now());

            let paragraphs: Vec<&str> = text.split("\n\n").take(4).collect();
            assert_eq!(paragraphs[3], "A fresh sandbox opens on the first-run screen: Skip for now goes on to Scan.");
            assert!(!paragraphs[3].starts_with("- [ ]"));
        }

        #[test]
        fn a_demo_world_lists_its_scenery_cases_and_checks_nothing() {
            let world = "feature = \"developer-mac\"\n[demo]\nnow = 1795000000\nshows = [\"trial.caches\"]\n\
                         [[case]]\nname = \"Xcode's build products\"\nkind = \"scenery\"\n\
                         [[case.file]]\npath = \"home/Library/Developer/Atlas.bin\"\nsize = 4096\n\
                         [[case]]\nname = \"a browser's cache\"\nkind = \"scenery\"\n\
                         [[case.file]]\npath = \"home/Library/Caches/cache.bin\"\nage = \"3d\"\n";

            let text = checklist(
                &[CaseFile::parse(world).unwrap()],
                &[],
                Path::new("/private/tmp/fresher-demo/overview"),
                super::now(),
            );

            assert_eq!(
                text,
                "# What the sandbox must show\n\nOpen the app on this sandbox, scan, clean everything it offers, and \
                 tick each case.\n\nBefore the first cleanup, a fresh sandbox asks you to accept the short \
                 agreement: Not now starts nothing; I understand goes on to the confirmation.\n\nA fresh sandbox opens on the first-run screen: Skip for now goes on to Scan.\n\n\
                 Suggestions shows one section at a time, each on its tab; one section alone has no tabs. On «Needs a \
                 step» and «Held back» the lines past the five largest are behind «Show … more», and the small ones are not \
                 listed: the last line says how many. A line that takes nothing on the disk does not show.\n\n## developer-mac\n\nA demo world: what it shows is not checked.\n\n\
                 - Xcode's build products\n- a browser's cache\n\n## Open the app on it\n\n```sh\n\
                 npm run dev:sandbox -- /private/tmp/fresher-demo/overview\n```\n"
            );
        }
    }
}
