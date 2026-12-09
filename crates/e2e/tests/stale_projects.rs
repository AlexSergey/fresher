//! The stale-projects module end to end: a fixture sandbox's home with `Code/` holding active, committed, stale and
//! recently built projects of several kinds and `Documents/` outside every project, every folder dated; the real
//! scanner (its reader seen through the facts lens, the module asking its tree after the walk), the modules the app
//! registers, the real settings file, scan cache and journal, and the real `DiskCleaner` reaching only inside the
//! sandbox, with a fake Trash. The change journal's answers are a fake a flow sets. The flows of the design's
//! section 4, "Core e2e"; flow 3's report is the golden file.
//!
//! `UPDATE_GOLDEN=1 cargo nextest run -p fresher-e2e --test stale_projects` rewrites
//! `fixtures/golden/stale-projects-flow.json`; the diff is reviewed.

#[cfg(test)]
mod support;

#[cfg(test)]
#[path = "support/tree.rs"]
mod tree;

#[cfg(test)]
#[path = "stale_projects_home/mod.rs"]
mod flow;

#[cfg(test)]
mod flows {
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::PathBuf;

    use fresher_core::{
        DangerLevel, Descent, Event, FindingOrder, FindingSet, FindingsQuery, IgnoreTarget, IgnoredEntry, ItemOutcome,
        MeaningGroup, PartKind, PlaceView, PutBackOutcome, ScanKind,
    };
    use serde_json::{Value, json};

    use crate::flow::{Flow, MODULE, Setup, left_out};
    use crate::tree::contents;

    const DEPENDENCIES: &str = "stale-projects.dependencies";
    const BUILD_OUTPUT: &str = "stale-projects.build-output";
    const PYTHON: &str = "stale-projects.python-environments";
    const CACHE: &str = "stale-projects.rust-build-cache";
    const TOOL: &str = "stale-projects.tool-caches";
    const PYTEST_CACHE: &str = "home/Code/py/.pytest_cache";
    const TAGGED: &str = "home/Code/py/tools/.cache";
    const DAILY_CACHE: &str = "home/Code/daily/target/debug/incremental";

    /// What the first scan offers, in the order `Flow::findings` sorts them: `tool`'s `target` (its incremental
    /// folder not offered again), the three stale `node_modules` (`shop`'s two, `site`'s), `py`'s environment, its
    /// `.pytest_cache` and its tagged `tools/.cache`, and `daily`'s incremental cache.
    const OFFERED: [(&str, &str); 8] = [
        (BUILD_OUTPUT, "home/Code/tool/target"),
        (DEPENDENCIES, "home/Code/shop/node_modules"),
        (DEPENDENCIES, "home/Code/shop/packages/web/node_modules"),
        (DEPENDENCIES, "home/Code/site/node_modules"),
        (PYTHON, "home/Code/py/.venv"),
        (TOOL, PYTEST_CACHE),
        (TOOL, TAGGED),
        (CACHE, DAILY_CACHE),
    ];
    /// What is the user's and never offered: source, git folders, framework output, marker files, the documents,
    /// `site`'s `cache` (its `CACHEDIR.TAG` is unsigned), and the rest of `daily`'s `target` (only its incremental
    /// cache is offered, never the whole `target`).
    const THE_USERS: [&str; 18] = [
        "home/Code/active",
        "home/Code/committed",
        "home/Code/older",
        "home/Code/daily/src",
        "home/Code/daily/Cargo.toml",
        "home/Code/daily/target/debug/deps",
        "home/Code/daily/target/llvm-cov-target",
        "home/Code/py/pyproject.toml",
        "home/Code/shop/package.json",
        "home/Code/shop/packages/web/package.json",
        "home/Code/site/cache",
        "home/Code/site/dist",
        "home/Code/site/src",
        "home/Code/site/package.json",
        "home/Code/tool/.git",
        "home/Code/tool/src",
        "home/Code/tool/Cargo.toml",
        "home/Documents",
    ];

    fn found(offered: &[(&str, &str)]) -> Vec<(String, String)> {
        let mut found: Vec<(String, String)> =
            offered.iter().map(|(category, path)| ((*category).to_owned(), (*path).to_owned())).collect();
        found.sort();
        found
    }

    fn everything() -> Vec<(String, String)> {
        found(&OFFERED)
    }

    /// The findings of the module only.
    fn ours(flow: &Flow) -> Vec<(String, String)> {
        flow.findings().into_iter().filter(|(category, _)| category.starts_with("stale-projects.")).collect()
    }

    fn contents_of(flow: &Flow, paths: &[&str]) -> Vec<BTreeMap<PathBuf, Vec<u8>>> {
        paths.iter().map(|path| contents(&flow.path(path))).collect()
    }

    fn total_bytes(flow: &Flow, paths: &[&str]) -> u64 {
        contents_of(flow, paths).iter().flat_map(BTreeMap::values).map(|bytes| bytes.len() as u64).sum()
    }

    /// The categories of the overview's totals, sorted.
    fn totals(flow: &Flow) -> Vec<String> {
        let mut totals: Vec<String> =
            flow.engine.overview().unwrap().totals.iter().map(|total| total.category.as_str().to_owned()).collect();
        totals.sort();
        totals
    }

    /// The place `names` below the scan root, each step a folder the user opened.
    fn place(flow: &Flow, names: &[&str]) -> PlaceView {
        let engine = &flow.engine;
        let root = engine.storage_map().unwrap().volumes[0].roots()[0];
        let mut view = engine.storage_place(root, Descent::Stay, 0, 100).unwrap();
        for name in names {
            let row = view.rows.iter().find(|row| row.node.name == *name).expect("the place has the row");
            view = engine.storage_place(row.node.id, Descent::Stay, 0, 100).unwrap();
        }
        view
    }

    /// The names of the children `place` lists, sorted.
    fn children(view: &PlaceView) -> Vec<&str> {
        let mut names: Vec<&str> = view.rows.iter().map(|row| row.node.name.as_str()).collect();
        names.sort_unstable();
        names
    }

    fn scan_kind(events: &[Event]) -> Option<&ScanKind> {
        events.iter().find_map(|event| match event {
            Event::ScanFinished { kind, .. } => Some(kind),
            _ => None,
        })
    }

    /// The findings held back, by category (its name without the module) and the left-out reason they give (without
    /// its prefix): their items and logical bytes. Each is checked to be High.
    fn held(flow: &Flow) -> Vec<(String, String, u32, u64)> {
        let query = FindingsQuery::new(None, None, FindingOrder::Found, 0, 1000).of_set(FindingSet::HeldBack);
        let mut sums: BTreeMap<(String, String), (u32, u64)> = BTreeMap::new();
        for finding in flow.engine.findings(&query).unwrap().findings.iter().map(fresher_core::Finding::finding) {
            assert_eq!(finding.danger(), DangerLevel::High);
            let category = finding.category().as_str().trim_start_matches("stale-projects.").to_owned();
            let reason = finding.reason().key().as_str().trim_start_matches("stale-projects.left-out.").to_owned();
            let sum = sums.entry((category, reason)).or_default();
            *sum = (sum.0 + 1, sum.1 + finding.sizes().logical.bytes());
        }
        sums.into_iter().map(|((category, reason), (items, bytes))| (category, reason, items, bytes)).collect()
    }

    /// Whether `held` holds `category` held back for `reason`: its items and logical bytes.
    fn held_for(flow: &Flow, category: &str, reason: &str) -> Option<(u32, u64)> {
        held(flow)
            .into_iter()
            .find(|(of, why, ..)| of == category && why == reason)
            .map(|(_, _, items, bytes)| (items, bytes))
    }

    /// Whether `left_out` holds `category` left out for `reason`: its items and logical bytes.
    fn kept(events: &[Event], category: &str, reason: &str) -> Option<(u32, u64)> {
        left_out(events)
            .into_iter()
            .find(|(of, why, ..)| of == category && why == reason)
            .map(|(_, _, items, bytes)| (items, bytes))
    }

    /// Flow 1: `active/` changed 3 days ago: its `node_modules` is held back, nothing of it is offered, and a cleanup
    /// of everything offered (every category whole) leaves its source, its `.git` and its `node_modules` as they were.
    pub(crate) fn nothing_of_an_active_project_is_offered() {
        let flow = Flow::new();

        let events = flow.scan();

        assert!(ours(&flow).iter().all(|(_, path)| !path.starts_with("home/Code/active")), "{:?}", ours(&flow));
        // `active` (4096 bytes), `committed` (8192) and `older` (16384): the three held `node_modules`.
        assert_eq!(held_for(&flow, "dependencies", "recent"), Some((3, 28672)));
        assert_eq!(kept(&events, "dependencies", "recent"), None);
        let active = contents_of(&flow, &["home/Code/active"]);
        let view = flow.engine.prepare_cleanup(&flow.everything()).unwrap();
        let (_, cleaned) = flow.clean(&view);
        assert_eq!(flow.outcomes(&view, &cleaned).len(), 8);
        assert_eq!(contents_of(&flow, &["home/Code/active"]), active, "src, .git and node_modules stay");
        assert!(flow.path("home/Code/active/node_modules/x/index.js").is_file());
    }

    /// Flow 2: `committed/`'s files and folders are 400 days old, its branch moved 3 days ago: its `node_modules` is
    /// held back and stays on disk.
    pub(crate) fn a_recent_commit_keeps_a_project_active() {
        let flow = Flow::new();

        let events = flow.scan();

        assert!(ours(&flow).iter().all(|(_, path)| !path.starts_with("home/Code/committed")));
        // 8192 bytes of `committed` among the three held.
        assert_eq!(held_for(&flow, "dependencies", "recent"), Some((3, 28672)));
        assert_eq!(kept(&events, "dependencies", "recent"), None);
        assert!(flow.path("home/Code/committed/node_modules/x/index.js").is_file());
    }

    /// Flow 3: the first scan offers every category; the report is the golden file.
    pub(crate) fn the_first_scan_offers_every_category() -> Value {
        let flow = Flow::new();

        let events = flow.scan();

        assert_eq!(ours(&flow), everything());
        // `daily`'s `target` is held back whole: `deps` (16384), the fresh coverage build (8192) and the offered
        // cache (4096); the coverage build alone is held back for `cache-recent`.
        assert_eq!(held_for(&flow, "build-output", "recent"), Some((1, 28672)));
        assert_eq!(held_for(&flow, "rust-build-cache", "cache-recent"), Some((1, 8192)));
        assert_eq!(
            held(&flow).iter().map(|(category, reason, ..)| (category.as_str(), reason.as_str())).collect::<Vec<_>>(),
            [("build-output", "recent"), ("dependencies", "recent"), ("rust-build-cache", "cache-recent")]
        );
        assert_eq!(left_out(&events), []);
        let page = flow.engine.findings(&FindingsQuery::new(None, None, FindingOrder::Found, 0, 1000)).unwrap();
        let mut entries: Vec<Value> = page
            .findings
            .iter()
            .filter(|finding| finding.module().as_str() == MODULE)
            .map(|finding| {
                let value = serde_json::to_value(finding).unwrap();
                json!({
                    "category": value["category"],
                    "path": value["removal"]["value"].as_str().map(|path| path.replace(&format!("{}/", flow.fixture.display()), "")),
                    "danger": value["danger"],
                    "title": value["title"],
                })
            })
            .collect();
        entries.sort_by_key(Value::to_string);
        json!({ "offered": entries, "held": held(&flow), "leftOut": left_out(&events) })
    }

    /// Flow 4: every offered item selected and the plan names Medium (the Python environment); the items go to the
    /// Trash and the journal and come back byte for byte; the user's source, `.git`, `dist`, marker files and the
    /// documents stay untouched.
    pub(crate) fn scan_confirm_trash_and_put_back() {
        let flow = Flow::new();
        flow.scan();
        assert_eq!(ours(&flow), everything());
        let offered: Vec<&str> = OFFERED.iter().map(|(_, path)| *path).collect();
        let before = contents_of(&flow, &offered);
        assert!(before.iter().all(|files| !files.is_empty()));
        let kept = contents_of(&flow, &THE_USERS);

        let view = flow.engine.prepare_cleanup(&flow.everything()).unwrap();

        assert_eq!(view.summary.count, 8);
        assert_eq!(view.summary.highest, DangerLevel::Medium);
        let (cleanup, cleaned) = flow.clean(&view);
        let outcomes = flow.outcomes(&view, &cleaned);
        let mut planned = offered.clone();
        planned.sort_unstable();
        assert_eq!(outcomes.iter().map(|(path, _)| path.as_str()).collect::<Vec<_>>(), planned);
        assert!(outcomes.iter().all(|(_, outcome)| *outcome == ItemOutcome::Moved), "{outcomes:?}");
        assert!(planned.iter().all(|path| !flow.path(path).exists()));
        assert_eq!(fs::read_dir(flow.sandbox.trash()).unwrap().count(), 8);
        assert_eq!(flow.journal().iter().filter(|record| record["type"] == "item").count(), 8);
        assert_eq!(contents_of(&flow, &THE_USERS), kept, "the user's files stay");
        assert!(flow.path("home/Code/daily/target/debug").is_dir(), "the kept target stays");

        let back = flow.engine.put_back(cleanup, None).unwrap();

        assert!(back.items.iter().all(|item| item.outcome == PutBackOutcome::PutBack), "{back:?}");
        assert_eq!(contents_of(&flow, &offered), before, "put back byte for byte");
        assert_eq!(contents_of(&flow, &THE_USERS), kept);
    }

    /// Flow 5: `site/` is offered; a file added to `site/src` (its folder's time now, after the flow's clock, so in the
    /// future) and the journal naming it: the rescan keeps `site`'s `node_modules` as `recent`, left out.
    pub(crate) fn a_change_in_a_stale_project_keeps_it() {
        let flow = Flow::with(&Setup { changed: vec![vec!["home/Code/site/src"]] });
        flow.scan();
        assert!(ours(&flow).contains(&(DEPENDENCIES.to_owned(), "home/Code/site/node_modules".to_owned())));
        fs::write(flow.path("home/Code/site/src/new.ts"), "export {};\n").unwrap();

        let events = flow.rescan();

        assert!(matches!(scan_kind(&events), Some(ScanKind::Rescan { .. })));
        let without: Vec<(&str, &str)> =
            OFFERED.iter().copied().filter(|(_, path)| *path != "home/Code/site/node_modules").collect();
        assert_eq!(ours(&flow), found(&without));
        // `site` (4096) is left out; the three held before stay held.
        assert_eq!(kept(&events, "dependencies", "recent"), Some((1, 4096)));
        assert_eq!(held_for(&flow, "dependencies", "recent"), Some((3, 28672)));
    }

    /// Flow 6: `older/` (300 days) is held back at the default 365 days; the setting moved to 200, the next scan
    /// offers it.
    pub(crate) fn the_setting_moves_the_days() {
        let flow = Flow::new();
        let older = (DEPENDENCIES.to_owned(), "home/Code/older/node_modules".to_owned());

        flow.scan();

        assert!(!ours(&flow).contains(&older));

        flow.set_days("stale-projects.unused-for-days", 200);
        let events = flow.scan();

        assert!(ours(&flow).contains(&older), "{:?}", ours(&flow));
        // `active` and `committed` stay held.
        assert_eq!(held_for(&flow, "dependencies", "recent"), Some((2, 12288)));
        assert_eq!(kept(&events, "dependencies", "recent"), None);
    }

    /// Flow 8: an offered `node_modules` is in the explained part; `tool/src` is among the user's folders; the browse
    /// view opens `tool/`, `tool/target/debug/incremental`, `daily/target/` and `Documents/build`, listing their
    /// children: nothing of the module is claimed whole.
    pub(crate) fn the_storage_map_explains_the_artifacts_and_keeps_the_rest_open() {
        let flow = Flow::new();
        flow.scan();

        let map = flow.engine.storage_map().unwrap();
        let groups = flow.engine.storage_meaning(0).unwrap();

        let offered: Vec<&str> = OFFERED.iter().map(|(_, path)| *path).collect();
        let explained = map.volumes[0].parts().iter().find(|part| part.kind == PartKind::Explained).unwrap();
        assert!(explained.sizes.logical.bytes() >= total_bytes(&flow, &["home/Code/shop/node_modules"]));
        assert!(explained.sizes.logical.bytes() <= total_bytes(&flow, &offered));
        let dependencies = groups.iter().find_map(|group| match group {
            MeaningGroup::Category(share) if share.category.as_str() == DEPENDENCIES => Some(share),
            _ => None,
        });
        assert_eq!(
            dependencies.map(|share| share.sizes.logical.bytes()),
            Some(total_bytes(
                &flow,
                &[
                    "home/Code/shop/node_modules",
                    "home/Code/shop/packages/web/node_modules",
                    "home/Code/site/node_modules"
                ]
            ))
        );

        let tool = place(&flow, &["Code", "tool"]);
        assert_eq!(children(&tool), [".git", "src", "target"]);
        let owner = |view: &PlaceView, name: &str| {
            view.rows
                .iter()
                .find(|row| row.node.name == name)
                .and_then(|row| row.node.owner)
                .map(|id| id.as_str().to_owned())
        };
        assert_eq!(owner(&tool, "src"), None);
        assert_eq!(owner(&tool, "target"), Some(BUILD_OUTPUT.to_owned()));
        let incremental = place(&flow, &["Code", "tool", "target", "debug", "incremental"]);
        assert_eq!(children(&incremental), ["x-1"]);
        let daily = place(&flow, &["Code", "daily", "target"]);
        assert_eq!(children(&daily), ["debug", "llvm-cov-target"]);
        let build = place(&flow, &["Documents", "build"]);
        assert_eq!(children(&build), ["drafts"]);
        assert_eq!(owner(&place(&flow, &["Code", "daily"]), "target"), None);
    }

    /// Flow 9: the build output ignored: its finding is in no total while the others stay; restoring brings it back
    /// without a scan.
    pub(crate) fn ignoring_the_build_output_keeps_it_out_of_every_total() {
        let flow = Flow::new();
        flow.scan();
        let all_totals = totals(&flow);
        assert!(all_totals.iter().any(|category| category == BUILD_OUTPUT));
        let found_bytes = |flow: &Flow| flow.engine.overview().unwrap().found.logical.bytes();
        let all_found = found_bytes(&flow);

        flow.engine.ignore(&IgnoreTarget::Category { category: BUILD_OUTPUT.into() }).unwrap();

        let without: Vec<(&str, &str)> = OFFERED.iter().copied().filter(|(of, _)| *of != BUILD_OUTPUT).collect();
        assert_eq!(ours(&flow), found(&without));
        assert_eq!(
            totals(&flow),
            all_totals.iter().filter(|category| *category != BUILD_OUTPUT).cloned().collect::<Vec<_>>()
        );
        assert!(found_bytes(&flow) < all_found);

        flow.engine.restore_ignored(&IgnoredEntry::Category { category: BUILD_OUTPUT.into() }).unwrap();

        assert_eq!(ours(&flow), everything());
        assert_eq!(totals(&flow), all_totals);
        assert_eq!(found_bytes(&flow), all_found);
    }

    /// Flow 10: `shop`'s `node_modules` alone to the Trash moves `shop`'s folder time (now, after the flow's clock, so
    /// in the future): the next scan (a rescan, the journal reporting `shop`) keeps `packages/web/node_modules` as
    /// `recent`, left out. The design's known risk, asserted so it stays known.
    pub(crate) fn a_stale_project_cleaned_once_looks_active_after() {
        let flow = Flow::with(&Setup { changed: vec![vec!["home/Code/shop"]] });
        flow.scan();
        let page = flow.engine.findings(&FindingsQuery::new(None, None, FindingOrder::Found, 0, 1000)).unwrap();
        let shop = page
            .findings
            .iter()
            .find(|finding| match finding.finding().subject() {
                fresher_core::Subject::Path(path) => path == &flow.path("home/Code/shop/node_modules"),
                fresher_core::Subject::External { .. } => false,
            })
            .expect("shop's node_modules is offered");
        let selection = serde_json::from_value(json!({ "findings": [shop.id()], "categories": [] })).unwrap();

        let view = flow.engine.prepare_cleanup(&selection).unwrap();
        let (_, cleaned) = flow.clean(&view);
        assert!(flow.outcomes(&view, &cleaned).iter().all(|(_, outcome)| *outcome == ItemOutcome::Moved));
        assert!(!flow.path("home/Code/shop/node_modules").exists());

        let events = flow.rescan();

        let without: Vec<(&str, &str)> =
            OFFERED.iter().copied().filter(|(_, path)| !path.starts_with("home/Code/shop")).collect();
        assert_eq!(ours(&flow), found(&without));
        assert_eq!(kept(&events, "dependencies", "recent"), Some((1, 4096)));
        assert_eq!(held_for(&flow, "dependencies", "recent"), Some((3, 28672)));
        assert!(flow.path("home/Code/shop/packages/web/node_modules").is_dir());
    }

    /// Flow 13: `active`'s `node_modules`, held back, is in no whole-category plan; picked by its id it is planned at
    /// High, asks the High tick, and goes to the Trash after the cleaner's checks.
    pub(crate) fn a_held_folder_picked_by_its_id_goes_at_high() {
        const ACTIVE: &str = "home/Code/active/node_modules";
        let flow = Flow::new();
        flow.scan();
        let whole = flow.engine.prepare_cleanup(&flow.everything()).unwrap();
        let planned: Vec<String> = whole
            .groups
            .iter()
            .flat_map(|group| &group.items)
            .filter_map(|item| Some(flow.relative_path(item.path.as_ref()?)))
            .collect();
        assert_eq!(planned.len(), OFFERED.len(), "{planned:?}");
        let query = FindingsQuery::new(None, None, FindingOrder::Found, 0, 1000).of_set(FindingSet::HeldBack);
        let page = flow.engine.findings(&query).unwrap();
        let active = page
            .findings
            .iter()
            .find(|finding| match finding.finding().subject() {
                fresher_core::Subject::Path(path) => path == &flow.path(ACTIVE),
                fresher_core::Subject::External { .. } => false,
            })
            .expect("active's node_modules is held back");

        let picked = serde_json::from_value(json!({ "findings": [active.id()], "categories": [] })).unwrap();
        let view = flow.engine.prepare_cleanup(&picked).unwrap();

        assert_eq!(view.summary.count, 1);
        assert_eq!(view.summary.highest, DangerLevel::High);
        let (_, cleaned) = flow.clean(&view);
        assert_eq!(flow.outcomes(&view, &cleaned), [(ACTIVE.to_owned(), ItemOutcome::Moved)]);
        assert!(!flow.path(ACTIVE).exists());
        assert!(flow.path("home/Code/active/src").exists(), "the project's source stays");
    }

    /// Flow 11: a folder holding `CACHEDIR.TAG` without the tool's signature, in a stale project, is never offered and
    /// nothing of it is touched.
    pub(crate) fn an_unsigned_tag_in_a_stale_project_is_never_offered() {
        let flow = Flow::new();

        flow.scan();

        assert!(flow.path("home/Code/site/cache/CACHEDIR.TAG").is_file());
        assert!(ours(&flow).iter().all(|(_, path)| !path.starts_with("home/Code/site/cache")), "{:?}", ours(&flow));
    }

    /// Flow 12: `py`'s `.pytest_cache` and its tagged `tools/.cache` are offered at Safe; both go to the sandbox's
    /// Trash and come back where they were.
    pub(crate) fn a_tool_cache_and_a_tagged_folder_go_to_the_trash_at_safe_and_come_back() {
        let flow = Flow::new();
        flow.scan();
        assert!(ours(&flow).contains(&(TOOL.to_owned(), PYTEST_CACHE.to_owned())), "{:?}", ours(&flow));
        assert!(ours(&flow).contains(&(TOOL.to_owned(), TAGGED.to_owned())), "{:?}", ours(&flow));
        let before = contents_of(&flow, &[PYTEST_CACHE, TAGGED]);
        assert!(before.iter().all(|files| !files.is_empty()));
        let page = flow.engine.findings(&FindingsQuery::new(None, None, FindingOrder::Found, 0, 1000)).unwrap();
        let ids: Vec<_> = page
            .findings
            .iter()
            .filter(|finding| match finding.finding().subject() {
                fresher_core::Subject::Path(path) => path == &flow.path(PYTEST_CACHE) || path == &flow.path(TAGGED),
                fresher_core::Subject::External { .. } => false,
            })
            .map(fresher_core::Finding::id)
            .collect();
        assert_eq!(ids.len(), 2);
        let selection = serde_json::from_value(json!({ "findings": ids, "categories": [] })).unwrap();

        let view = flow.engine.prepare_cleanup(&selection).unwrap();

        assert_eq!(view.summary.count, 2);
        assert_eq!(view.summary.highest, DangerLevel::Safe);
        let (cleanup, cleaned) = flow.clean(&view);
        let outcomes = flow.outcomes(&view, &cleaned);
        assert!(outcomes.iter().all(|(_, outcome)| *outcome == ItemOutcome::Moved), "{outcomes:?}");
        assert!(!flow.path(PYTEST_CACHE).exists() && !flow.path(TAGGED).exists());
        assert_eq!(fs::read_dir(flow.sandbox.trash()).unwrap().count(), 2);

        let back = flow.engine.put_back(cleanup, None).unwrap();

        assert!(back.items.iter().all(|item| item.outcome == PutBackOutcome::PutBack), "{back:?}");
        assert_eq!(contents_of(&flow, &[PYTEST_CACHE, TAGGED]), before, "put back where they were");
    }
}

mod negative {
    use crate::flows;

    #[test]
    fn nothing_of_an_active_project_is_offered() {
        flows::nothing_of_an_active_project_is_offered();
    }

    #[test]
    fn a_recent_commit_keeps_a_project_active() {
        flows::a_recent_commit_keeps_a_project_active();
    }

    #[test]
    fn a_change_in_a_stale_project_keeps_it() {
        flows::a_change_in_a_stale_project_keeps_it();
    }

    #[test]
    fn ignoring_the_build_output_keeps_it_out_of_every_total() {
        flows::ignoring_the_build_output_keeps_it_out_of_every_total();
    }

    #[test]
    fn a_stale_project_cleaned_once_looks_active_after() {
        flows::a_stale_project_cleaned_once_looks_active_after();
    }

    #[test]
    fn an_unsigned_tag_in_a_stale_project_is_never_offered() {
        flows::an_unsigned_tag_in_a_stale_project_is_never_offered();
    }
}

mod positive {
    use crate::flows;
    use crate::support::check_golden;

    #[test]
    fn the_first_scan_offers_every_category() {
        check_golden("stale-projects-flow", &flows::the_first_scan_offers_every_category());
    }

    #[test]
    fn a_held_folder_picked_by_its_id_goes_at_high() {
        flows::a_held_folder_picked_by_its_id_goes_at_high();
    }

    #[test]
    fn scan_confirm_trash_and_put_back() {
        flows::scan_confirm_trash_and_put_back();
    }

    #[test]
    fn a_tool_cache_and_a_tagged_folder_go_to_the_trash_at_safe_and_come_back() {
        flows::a_tool_cache_and_a_tagged_folder_go_to_the_trash_at_safe_and_come_back();
    }

    #[test]
    fn the_setting_moves_the_days() {
        flows::the_setting_moves_the_days();
    }

    #[test]
    fn the_storage_map_explains_the_artifacts_and_keeps_the_rest_open() {
        flows::the_storage_map_explains_the_artifacts_and_keeps_the_rest_open();
    }
}
