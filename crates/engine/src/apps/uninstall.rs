//! An app's uninstall plan: one finding the engine makes itself (never in the results) that moves the bundle and the
//! parts of the user's choice together, rehearsed and kept as the pending plan by the code every plan is made by, and
//! confirmed with `confirm_cleanup`. The app is judged from the engine's own listing, asked again now, both when the
//! plan is prepared and when it is confirmed.

use std::path::{Path, PathBuf};

use fresher_core::{
    AppId, AppOffer, ByteSize, CleanupPlanView, CommandError, Finding, InstalledApp, MAX_PARTS, NewFinding, NotOffered,
    Parts, Removal, Subject, Text, TextArg, UninstallChoice, uninstall_category, uninstall_title,
};

use super::cache::{self, Facts};
use super::list::{self, CopyBundle, Listed};
use super::{committed, find, listing, management, protection, running};
use crate::cleanup::{InPart, Planned, Purpose, apps_folders, holds, rehearse_and_keep};
use crate::engine::Shared;
use crate::error::{EngineError, lock};
use crate::results::{Committed, add};

/// Prepares the uninstall of app `id` with `choice` and keeps it as the pending plan in place of any other.
///
/// Refused while an operation runs (`Busy`), for an app of another state or one the list leaves out (`UnknownApp`),
/// and `UninstallRefused` when the app is not offered now (asked again: the apps running now among it), its bundle is
/// not on disk as listed (`Unmeasured`), or the bundle and its parts are more than one item may hold
/// (`TooManyFiles`, never truncated). A part the rehearsal refuses leaves the whole item out with its reason. A choice
/// at High (`Everything`) is refused with `HighWithheld` while High is withheld, before anything is read.
///
/// Of an app installed at several paths, only the copy macOS opens may remove everything (`OtherCopy` for another
/// copy); while every other copy is offered, its `Everything` moves their bundles too, in the same item, each checked
/// as the app is (offered now, on disk as listed).
pub(crate) fn prepare(shared: &Shared, id: AppId, choice: UninstallChoice) -> Result<CleanupPlanView, CommandError> {
    if !shared.high.offers(uninstall_category(choice).danger()) {
        return Err(CommandError::HighWithheld);
    }
    lock(&shared.machine)?.idle()?;
    let deaths = lock(&shared.pending)?.kill();
    let (committed, scanning) = committed(shared)?;
    let (installed, _) = find(shared, &committed, id)?;
    let listed = super::listed(shared, &committed, installed, &protection(shared));
    let facts = cache::facts(shared, committed.state.id(), installed, &listed, scanning)?;
    let (app, row) = offered(shared, &committed, id, &facts)?;
    if choice == UninstallChoice::Everything && row.other_copy.is_some() {
        return Err(CommandError::UninstallRefused { reason: NotOffered::OtherCopy });
    }
    let copies: &[CopyBundle] = if choice == UninstallChoice::Everything { &row.copies } else { &[] };
    for copy in copies {
        offered(shared, &committed, copy_id(&committed, copy), &facts)?;
    }
    let paths = paths(&app, &row, copies, choice, |bundle| management::guards(shared, bundle))?;
    let bundles: Vec<PathBuf> = copies.iter().map(|copy| copy.path.clone()).collect();
    // A path removed in part counts no size and may still allocate what it did before: no growth up to that.
    let before = row.cut.iter().filter(|(path, _)| paths.contains(path)).map(|&(_, allocated)| allocated);
    let before: Vec<ByteSize> = before.collect();
    let (finding, scan, roots) = {
        let mut results = lock(&shared.results)?;
        let scan = results.last().ok_or(CommandError::NoScan)?.scan;
        let finding_id = results.take_id().ok_or(EngineError::FindingIdsExhausted)?;
        let finding = finding(finding_id, &app, &row, copies, choice, paths, facts_removability(&facts, &row))?;
        let every_bundle = std::iter::once(&app.path).chain(&bundles);
        (finding, scan, roots(shared, results.walked_roots(), every_bundle))
    };
    let purpose = Purpose::Uninstall { id, app: app.bundle_id.clone(), bundle: app.path.clone(), copies: bundles };
    // Nothing is left out for having gone in part: the row counts no size of it, so the user may still uninstall.
    let growth_base = before.into_iter().try_fold(finding.finding().sizes().allocated, ByteSize::checked_add);
    let in_part = InPart::default();
    rehearse_and_keep(shared, Planned { deaths, scan, roots, in_part, growth_base, purpose }, &[&finding])
}

/// The uninstall of app `id`, of bundle `bundle`, judged again before its confirmation acts: the state and the
/// bundle it was made for, the app still offered now (the apps running now asked again) and its bundle on disk as
/// listed. A plan that takes the other `copies` of the app is gone (`PlanGone`) unless the app is still the copy
/// macOS opens, its other copies are still those, and each is still offered now and on disk as listed. The facts are
/// the ones the plan was made with, never measured here: the caller holds the state's lock.
pub(crate) fn judge_again(shared: &Shared, id: AppId, bundle: &Path, copies: &[PathBuf]) -> Result<(), CommandError> {
    let committed = lock(&shared.results)?.committed().ok_or(CommandError::PlanGone)?;
    let facts = cache::kept(shared, committed.state.id())?
        .ok_or(CommandError::UninstallRefused { reason: NotOffered::Unmeasured })?;
    let (app, row) = offered(shared, &committed, id, &facts)?;
    if app.path != bundle {
        return Err(CommandError::PlanGone);
    }
    if copies.is_empty() {
        return Ok(());
    }
    if !row.copies.iter().map(|copy| &copy.path).eq(copies) {
        tracing::warn!("the copies of an app changed since its plan; it is not uninstalled");
        return Err(CommandError::PlanGone);
    }
    for copy in &row.copies {
        offered(shared, &committed, copy_id(&committed, copy), &facts).map_err(|_| CommandError::PlanGone)?;
    }
    Ok(())
}

/// The id of another copy of an app in `committed`.
fn copy_id(committed: &Committed, copy: &CopyBundle) -> AppId {
    AppId::new(committed.state.id(), u32::try_from(copy.index).unwrap_or(u32::MAX))
}

/// App `id` of `committed` and its row, when it is offered now: its offer judged with the apps running now, and its
/// bundle on disk as the listing named it.
fn offered(
    shared: &Shared,
    committed: &Committed,
    id: AppId,
    facts: &Facts,
) -> Result<(InstalledApp, Listed), CommandError> {
    let (installed, index) = find(shared, committed, id)?;
    let app = installed.get(index).ok_or(CommandError::UnknownApp { id })?;
    let protection = protection(shared);
    let running = running(shared);
    let listed = super::listed(shared, committed, installed, &protection);
    let twins = super::twins(shared, installed, &listed, facts, running.as_deref());
    let listing = listing(shared, committed, installed, &protection, facts, running.as_deref(), &twins);
    let row = list::row(&listing, index, app);
    if let AppOffer::NotOffered { reason, .. } = row.offer {
        return Err(CommandError::UninstallRefused { reason });
    }
    if !shared.ports.system.apps.is_as_listed(&app.path) {
        tracing::warn!("an app's bundle is not on disk as it was listed; it is not uninstalled");
        return Err(CommandError::UninstallRefused { reason: NotOffered::Unmeasured });
    }
    Ok((app.clone(), row))
}

/// The bundles App Management `guards` first, then the others (the bundle before the other `copies`' bundles in
/// each), then every part of `row` that goes with `choice`, in the table's order; at most `MAX_PARTS`. A guarded
/// bundle the system refuses then ends the item before anything moved: the app is never left half removed.
fn paths(
    app: &InstalledApp,
    row: &Listed,
    copies: &[CopyBundle],
    choice: UninstallChoice,
    guards: impl Fn(&Path) -> bool,
) -> Result<Vec<PathBuf>, CommandError> {
    let bundles = std::iter::once(&app.path).chain(copies.iter().map(|copy| &copy.path));
    let (guarded, unguarded): (Vec<&PathBuf>, Vec<&PathBuf>) = bundles.partition(|bundle| guards(bundle));
    let going = row.parts.iter().filter(|part| part.goes_with(choice)).map(|part| part.path.clone());
    let paths: Vec<PathBuf> = guarded.into_iter().chain(unguarded).cloned().chain(going).collect();
    if paths.len() > MAX_PARTS {
        return Err(CommandError::UninstallRefused { reason: NotOffered::TooManyFiles });
    }
    Ok(paths)
}

/// The bundle's removability, from the facts the row was judged with.
fn facts_removability(facts: &Facts, row: &Listed) -> fresher_core::Removability {
    facts
        .get(row.index)
        .and_then(Option::as_ref)
        .and_then(|facts| facts.as_ref().ok())
        .map_or(fresher_core::Removability::NeedsAdministrator, fresher_core::BundleFacts::removability)
}

/// The uninstall's one finding, numbered `id`: the choice's category, about the first of `paths` (the bundle, or the
/// other copy's bundle that goes before it), moving `paths` together (that one alone when nothing else goes), sized
/// as their sum, the other `copies`' bundles included.
fn finding(
    id: fresher_core::FindingId,
    app: &InstalledApp,
    row: &Listed,
    copies: &[CopyBundle],
    choice: UninstallChoice,
    paths: Vec<PathBuf>,
    removability: fresher_core::Removability,
) -> Result<Finding, CommandError> {
    let going = row.parts.iter().filter(|part| paths.contains(&part.path)).map(|part| part.sizes);
    let sizes = copies.iter().map(|copy| copy.sizes).chain(going).fold(row.bundle, add);
    let subject = paths.first().cloned().unwrap_or_else(|| app.path.clone());
    let removal = if paths.len() == 1 {
        Removal::MoveToTrash(subject.clone())
    } else {
        Removal::MoveTogether(Parts::new(paths).map_err(EngineError::Parts)?)
    };
    let reason = Text::new(choice.reason_key())
        .with("app", TextArg::Text(app.name.clone()))
        .with("size", TextArg::Size(sizes.logical));
    let new = NewFinding::new(
        &uninstall_category(choice),
        format!("uninstall/{}", app.bundle_id.as_str()),
        Subject::Path(subject),
        sizes,
        uninstall_title(&app.name),
        reason,
        removal,
    )
    .for_app(app.bundle_id.clone());
    Ok(Finding::new(id, new, removability))
}

/// The plan's roots: what the last scan walked, and the apps folder that holds each of `bundles` when none of them
/// does.
fn roots<'a>(shared: &Shared, mut roots: Vec<PathBuf>, bundles: impl Iterator<Item = &'a PathBuf>) -> Vec<PathBuf> {
    let home = shared.home();
    let folders = apps_folders(&*shared.ports.system.known_folders);
    for bundle in bundles {
        if !holds(&roots, bundle, home.as_deref()) {
            roots.extend(folders.iter().find(|folder| bundle.starts_with(folder)).cloned());
        }
    }
    roots
}

#[cfg(test)]
#[path = "uninstall_tests.rs"]
mod tests;
