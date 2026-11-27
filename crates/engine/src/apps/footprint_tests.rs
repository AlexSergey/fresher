use std::collections::BTreeSet;
use std::path::Path;

use fresher_core::{Access, FootprintKind, InstalledApp, KeptReason, LaunchAgent, NodeKind, StateId, Timestamp};
use fresher_testing::{FakeKnownFolders, FixedDiskState, installed_app, signed_by};

use super::{FootprintCx, Twin, footprint};
use crate::testing::bytes;

const TEAM: &str = "ABCDE12345";

/// A state of `entries` (paths under `/home/Library`) of one byte each, with every folder that holds them.
fn state(entries: &[(&str, NodeKind)]) -> FixedDiskState {
    let mut folders = BTreeSet::new();
    let mut leaves = Vec::new();
    for &(relative, kind) in entries {
        let path = Path::new("/home/Library").join(relative);
        folders.extend(path.ancestors().skip(1).filter(|at| at.starts_with("/home")).map(Path::to_path_buf));
        leaves.push((path, kind, bytes(1)));
    }
    let leaves: Vec<_> = leaves.into_iter().filter(|(path, _, _)| !folders.contains(path)).collect();
    let folders = folders.into_iter().map(|path| (path, NodeKind::Folder, bytes(1)));
    FixedDiskState::new(StateId::new(1), Timestamp::from_secs(0), folders.chain(leaves))
}

/// A state of the folders `names` under `/home/Library`.
fn of_folders(names: &[&str]) -> FixedDiskState {
    let entries: Vec<(&str, NodeKind)> = names.iter().map(|&name| (name, NodeKind::Folder)).collect();
    state(&entries)
}

fn app(id: &str, name: &str) -> InstalledApp {
    installed_app(id, name, "1.0").unwrap()
}

fn team(app: InstalledApp) -> InstalledApp {
    signed_by(app, TEAM).unwrap()
}

fn editor() -> InstalledApp {
    app("com.example.Editor", "Editor")
}

/// `editor()` at another path: a second copy of the same app.
fn copy() -> InstalledApp {
    InstalledApp { path: "/home/Applications/Editor.app".into(), ..editor() }
}

const GRANTED: FootprintCx<'static> =
    FootprintCx { other_apps_data: Access::Granted, ignored: &[], complete: true, twins: &[], launch_agents: &[] };

/// A host id of the newer form, a UUID.
const HOST: &str = "0A1B2C3D-4E5F-6789-ABCD-EF0123456789";

/// The launch agent `name` of `/home/Library/LaunchAgents` that runs `program`.
fn agent(name: &str, program: &str) -> LaunchAgent {
    LaunchAgent { plist: Path::new("/home/Library/LaunchAgents").join(name), program: program.into() }
}

/// `GRANTED` with `launch_agents`.
fn with_agents(launch_agents: &[LaunchAgent]) -> FootprintCx<'_> {
    FootprintCx { launch_agents, ..GRANTED }
}

/// `editor()` in `/Applications` at 1.1 and its 1.0 copy in `/home/Applications`, both signed by `TEAM`.
fn twins() -> [InstalledApp; 2] {
    let newer = InstalledApp { version: Some("1.1".into()), ..team(editor()) };
    [newer, team(copy())]
}

/// The twin of `twins()`: the carrier is the newer copy, 0; `offered` tells whether the older one is offered now.
fn twin(offered: bool) -> [Twin; 1] {
    [Twin { copies: vec![0, 1], carrier: 0, offered }]
}

/// `GRANTED` with `twins`.
fn with_twins(twins: &[Twin]) -> FootprintCx<'_> {
    FootprintCx { twins, ..GRANTED }
}

type Found = (FootprintKind, String, Option<KeptReason>);

/// The parts of `installed[at]` in `state`, as (kind, path under `/home/Library`, kept reason).
fn parts(state: &FixedDiskState, installed: &[InstalledApp], at: usize, cx: &FootprintCx<'_>) -> Vec<Found> {
    let folders = FakeKnownFolders::home_layout("/home");
    footprint(state, &folders, installed, at, cx)
        .into_iter()
        .map(|part| {
            let relative = part.path.strip_prefix("/home/Library").unwrap().to_string_lossy().into_owned();
            (part.kind, relative, part.kept)
        })
        .collect()
}

fn found(kind: FootprintKind, path: &str, kept: Option<KeptReason>) -> Found {
    (kind, path.to_owned(), kept)
}

mod negative {
    use std::path::{Path, PathBuf};

    use fresher_core::{Access, BundleId, Completeness, FootprintKind, KeptReason, NodeKind, NotScanned, Sizes};
    use fresher_testing::FixedDiskState;

    use super::{
        FootprintCx, GRANTED, HOST, TEAM, agent, app, copy, editor, found, of_folders, parts, state, team, twin, twins,
        with_agents, with_twins,
    };

    #[test]
    fn a_byhost_plist_of_a_look_alike_id_is_not_a_part() {
        let look_alike = format!("Preferences/ByHost/com.example.EditorPro.{HOST}.plist");
        let more = format!("Preferences/ByHost/com.example.Editor.Pro.{HOST}.plist");
        let state = state(&[(look_alike.as_str(), NodeKind::File), (more.as_str(), NodeKind::File)]);

        assert_eq!(parts(&state, &[editor()], 0, &GRANTED), []);
    }

    #[test]
    fn a_byhost_plist_without_a_host_id_is_not_a_part() {
        let state = state(&[
            ("Preferences/ByHost/com.example.Editor.plist", NodeKind::File),
            ("Preferences/ByHost/com.example.Editor.0123456789.plist", NodeKind::File),
            ("Preferences/ByHost/com.example.Editor.0123456789AG.plist", NodeKind::File),
            ("Preferences/ByHost/com.example.Editor.0A1B2C3D4E-5F-6789-ABCD-EF0123456789.plist", NodeKind::File),
            ("Preferences/ByHost/com.example.Editor.0A1B2C3D-4E5F-6789-ABCD-EF012345678.plist", NodeKind::File),
            ("Preferences/ByHost/com.example.Editor.0A1B2C3D-4E5F-6789-ABCD-EF0123456789", NodeKind::File),
        ]);

        assert_eq!(parts(&state, &[editor()], 0, &GRANTED), []);
    }

    #[test]
    fn an_agent_whose_program_is_outside_the_bundle_is_not_a_part() {
        let state = state(&[
            ("LaunchAgents/org.tools.agent.plist", NodeKind::File),
            ("LaunchAgents/org.tools.bundle.plist", NodeKind::File),
        ]);
        let agents = [
            agent("org.tools.agent.plist", "/usr/local/bin/agent"),
            agent("org.tools.bundle.plist", "/Applications/Editor.app"),
        ];

        assert_eq!(parts(&state, &[editor()], 0, &with_agents(&agents)), []);
    }

    #[test]
    fn an_agent_whose_program_is_in_a_sibling_named_alike_is_not_a_part() {
        let state = state(&[("LaunchAgents/org.tools.agent.plist", NodeKind::File)]);
        let agents = [agent("org.tools.agent.plist", "/Applications/Editor.app2/Contents/MacOS/agent")];

        assert_eq!(parts(&state, &[editor()], 0, &with_agents(&agents)), []);
    }

    #[test]
    fn an_agent_named_after_the_id_that_runs_another_app_is_not_a_part() {
        let state = state(&[("LaunchAgents/com.example.Editor.plist", NodeKind::File)]);
        let agents = [agent("com.example.Editor.plist", "/Applications/Viewer.app/Contents/MacOS/agent")];
        let installed = [editor(), app("com.example.Viewer", "Viewer")];

        assert_eq!(parts(&state, &installed, 0, &with_agents(&agents)), []);
    }

    #[test]
    fn the_carrier_keeps_an_agent_of_a_copy_not_offered() {
        let state = state(&[("LaunchAgents/org.tools.agent.plist", NodeKind::File)]);
        let agents = [agent("org.tools.agent.plist", "/home/Applications/Editor.app/Contents/MacOS/agent")];
        let twin = twin(false);
        let cx = FootprintCx { launch_agents: &agents, ..with_twins(&twin) };

        assert_eq!(
            parts(&state, &twins(), 0, &cx),
            [found(
                FootprintKind::LaunchAgents,
                "LaunchAgents/org.tools.agent.plist",
                Some(KeptReason::SharedWithCopy)
            )]
        );
    }

    #[test]
    fn application_scripts_need_other_apps_data() {
        let state = of_folders(&["Application Scripts/com.example.Editor"]);

        for access in [Access::Denied, Access::NotAsked, Access::Unknown] {
            let cx = FootprintCx { other_apps_data: access, ..GRANTED };
            assert_eq!(
                parts(&state, &[editor()], 0, &cx),
                [found(
                    FootprintKind::Container,
                    "Application Scripts/com.example.Editor",
                    Some(KeptReason::NeedsPermission)
                )],
                "{access:?}"
            );
        }
    }

    #[test]
    fn a_look_alike_id_is_not_a_part() {
        let state = of_folders(&["Caches/com.example.Editorx", "Application Support/com.example.Editorx"]);

        assert_eq!(parts(&state, &[editor()], 0, &GRANTED), []);
    }

    #[test]
    fn a_vendor_folder_is_not_a_part() {
        let state = of_folders(&["Caches/com.example", "Application Support/com.example", "Logs/com"]);

        assert_eq!(parts(&state, &[editor()], 0, &GRANTED), []);
    }

    #[test]
    fn a_helper_s_folder_of_another_app_is_not_a_part() {
        let installed = [app("com.example.Suite", "Suite"), app("com.example.Suite.Writer", "Writer")];
        let state = state(&[
            ("Caches/com.example.Suite.Writer", NodeKind::Folder),
            ("LaunchAgents/com.example.Suite.Writer.agent.plist", NodeKind::File),
        ]);

        assert_eq!(parts(&state, &installed, 0, &GRANTED), []);
        assert_eq!(
            parts(&state, &installed, 1, &GRANTED),
            [
                found(FootprintKind::Caches, "Caches/com.example.Suite.Writer", None),
                found(FootprintKind::LaunchAgents, "LaunchAgents/com.example.Suite.Writer.agent.plist", None),
            ]
        );
    }

    #[test]
    fn a_name_without_the_shape_is_not_a_part() {
        let state = state(&[
            ("Preferences/com.example.Editor.plist.bak", NodeKind::File),
            ("LaunchAgents/com.example.Editorx.plist", NodeKind::File),
            ("LaunchAgents/com.example.Editor", NodeKind::File),
            ("Saved Application State/com.example.Editor", NodeKind::Folder),
            ("Caches/com.example.Editor.ShipIt", NodeKind::Folder),
            ("Preferences/.plist", NodeKind::File),
            ("Group Containers/ABCDE12345", NodeKind::Folder),
            ("Group Containers/ABCDE12345.", NodeKind::Folder),
        ]);

        assert_eq!(parts(&state, &[team(editor())], 0, &GRANTED), []);
    }

    #[test]
    fn an_index_past_the_list_has_no_part() {
        let state = of_folders(&["Caches/com.example.Editor"]);

        assert_eq!(parts(&state, &[editor()], 1, &GRANTED), []);
    }

    #[test]
    fn a_part_another_app_also_names_stays_shared_not_shared_with_copy() {
        let mut suite = app("com.example.Suite", "Suite");
        suite.helpers = vec![BundleId::new("com.example.Editor").unwrap()];
        let [newer, older] = twins();
        let installed = [newer, older, suite];
        let state = of_folders(&["Caches/com.example.Editor"]);
        let shared = [found(FootprintKind::Caches, "Caches/com.example.Editor", Some(KeptReason::Shared))];

        assert_eq!(parts(&state, &installed, 0, &with_twins(&twin(true))), shared);
        assert_eq!(parts(&state, &installed, 1, &with_twins(&twin(true))), shared);
    }

    #[test]
    fn an_incomplete_scan_keeps_a_twin_part_shared() {
        let state = of_folders(&["Caches/com.example.Editor"]);
        let twin = twin(true);
        let cx = FootprintCx { complete: false, ..with_twins(&twin) };
        let shared = [found(FootprintKind::Caches, "Caches/com.example.Editor", Some(KeptReason::Shared))];

        assert_eq!(parts(&state, &twins(), 0, &cx), shared);
        assert_eq!(parts(&state, &twins(), 1, &cx), shared);
    }

    #[test]
    fn the_older_copy_keeps_the_shared_data_as_shared_with_copy() {
        let team_folder = format!("Group Containers/{TEAM}.editor");
        let state = of_folders(&["Caches/com.example.Editor", &team_folder]);

        for offered in [false, true] {
            assert_eq!(
                parts(&state, &twins(), 1, &with_twins(&twin(offered))),
                [
                    found(FootprintKind::Caches, "Caches/com.example.Editor", Some(KeptReason::SharedWithCopy)),
                    found(FootprintKind::GroupContainer, &team_folder, Some(KeptReason::SharedWithCopy)),
                ],
                "offered: {offered}"
            );
        }
    }

    #[test]
    fn the_carrier_keeps_it_too_while_a_copy_is_not_offered() {
        let team_folder = format!("Group Containers/{TEAM}.editor");
        let state = of_folders(&["Caches/com.example.Editor", &team_folder]);

        assert_eq!(
            parts(&state, &twins(), 0, &with_twins(&twin(false))),
            [
                found(FootprintKind::Caches, "Caches/com.example.Editor", Some(KeptReason::SharedWithCopy)),
                found(FootprintKind::GroupContainer, &team_folder, Some(KeptReason::SharedWithCopy)),
            ]
        );
    }

    #[test]
    fn a_group_container_another_app_of_the_team_uses_stays_team_shared() {
        let [newer, older] = twins();
        let installed = [newer, older, team(app("com.example.Viewer", "Viewer"))];
        let team_folder = format!("Group Containers/{TEAM}.editor");
        let state = of_folders(&[&team_folder]);
        let kept = [found(FootprintKind::GroupContainer, &team_folder, Some(KeptReason::TeamShared))];

        assert_eq!(parts(&state, &installed, 0, &with_twins(&twin(true))), kept);
        assert_eq!(parts(&state, &installed, 1, &with_twins(&twin(true))), kept);
    }

    #[test]
    fn a_helper_id_another_app_has_keeps_the_data_shared() {
        let mut suite = app("com.example.Suite", "Suite");
        suite.helpers = vec![BundleId::new("com.example.Editor").unwrap()];
        let state = of_folders(&["Caches/com.example.Editor"]);

        assert_eq!(
            parts(&state, &[editor(), suite], 0, &GRANTED),
            [found(FootprintKind::Caches, "Caches/com.example.Editor", Some(KeptReason::Shared))]
        );
    }

    #[test]
    fn a_group_container_of_a_shared_team_is_kept() {
        let installed = [team(editor()), team(app("com.example.Viewer", "Viewer"))];
        let state = of_folders(&["Group Containers/ABCDE12345.shared"]);
        let kept =
            [found(FootprintKind::GroupContainer, "Group Containers/ABCDE12345.shared", Some(KeptReason::TeamShared))];

        assert_eq!(parts(&state, &installed, 0, &GRANTED), kept);
        assert_eq!(parts(&state, &installed, 1, &GRANTED), kept);
    }

    #[test]
    fn an_app_without_a_team_keeps_its_group_containers() {
        let state = of_folders(&["Group Containers/group.com.example.Editor", "Group Containers/ABCDE12345.x"]);

        assert_eq!(
            parts(&state, &[editor()], 0, &GRANTED),
            [found(
                FootprintKind::GroupContainer,
                "Group Containers/group.com.example.Editor",
                Some(KeptReason::TeamShared)
            )]
        );
    }

    #[test]
    fn a_group_container_of_another_prefix_is_kept_even_with_a_team() {
        let state = of_folders(&["Group Containers/group.com.example.Editor"]);

        assert_eq!(
            parts(&state, &[team(editor())], 0, &GRANTED),
            [found(
                FootprintKind::GroupContainer,
                "Group Containers/group.com.example.Editor",
                Some(KeptReason::TeamShared)
            )]
        );
    }

    #[test]
    fn a_link_is_kept() {
        let state = state(&[("Caches/com.example.Editor", NodeKind::Link)]);

        assert_eq!(
            parts(&state, &[editor()], 0, &GRANTED),
            [found(FootprintKind::Caches, "Caches/com.example.Editor", Some(KeptReason::Link))]
        );
    }

    #[test]
    fn a_container_without_other_apps_data_is_kept() {
        let team_folder = format!("Group Containers/{TEAM}.editor");
        let state = of_folders(&["Containers/com.example.Editor", &team_folder]);

        for access in [Access::Denied, Access::NotAsked, Access::Unknown] {
            let cx =
                FootprintCx { other_apps_data: access, ignored: &[], complete: true, twins: &[], launch_agents: &[] };
            assert_eq!(
                parts(&state, &[team(editor())], 0, &cx),
                [
                    found(FootprintKind::Container, "Containers/com.example.Editor", Some(KeptReason::NeedsPermission)),
                    found(FootprintKind::GroupContainer, &team_folder, Some(KeptReason::NeedsPermission)),
                ],
                "{access:?}"
            );
        }
    }

    #[test]
    fn a_folder_not_read_in_full_is_kept() {
        let path = Path::new("/home/Library/Caches/com.example.Editor");
        let unread = of_folders(&["Caches/com.example.Editor"]).with_not_scanned(path, NotScanned::Avoided);
        let partial = FixedDiskState::new(
            fresher_core::StateId::new(1),
            fresher_core::Timestamp::from_secs(0),
            [
                ("/home/Library".into(), NodeKind::Folder, Sizes::ZERO),
                ("/home/Library/Caches".into(), NodeKind::Folder, Sizes::ZERO),
                (path.to_path_buf(), NodeKind::Folder, Sizes { completeness: Completeness::Partial, ..Sizes::ZERO }),
            ],
        );
        let kept = [found(FootprintKind::Caches, "Caches/com.example.Editor", Some(KeptReason::NotScanned))];

        assert_eq!(parts(&unread, &[editor()], 0, &GRANTED), kept);
        assert_eq!(parts(&partial, &[editor()], 0, &GRANTED), kept);
    }

    #[test]
    fn an_ignored_folder_is_kept() {
        let state = of_folders(&["Caches/com.example.Editor/inner"]);
        let kept = [found(FootprintKind::Caches, "Caches/com.example.Editor", Some(KeptReason::Ignored))];

        for ignored in [
            "/home/Library/Caches/com.example.Editor",
            "/home/Library/Caches/com.example.Editor/inner",
            "/home/Library",
        ] {
            let ignored = [PathBuf::from(ignored)];
            let cx = FootprintCx {
                other_apps_data: Access::Granted,
                ignored: &ignored,
                complete: true,
                twins: &[],
                launch_agents: &[],
            };
            assert_eq!(parts(&state, &[editor()], 0, &cx), kept, "{ignored:?}");
        }
    }

    #[test]
    fn every_part_is_kept_when_the_installed_list_is_not_complete() {
        let state = of_folders(&["Caches/com.example.Editor", "Application Support/com.example.Editor"]);
        let cx = FootprintCx {
            other_apps_data: Access::Granted,
            ignored: &[],
            complete: false,
            twins: &[],
            launch_agents: &[],
        };

        assert_eq!(
            parts(&state, &[editor()], 0, &cx),
            [
                found(FootprintKind::Caches, "Caches/com.example.Editor", Some(KeptReason::Shared)),
                found(FootprintKind::Support, "Application Support/com.example.Editor", Some(KeptReason::Shared)),
            ]
        );
    }

    #[test]
    fn a_part_named_only_by_a_foreign_helper_is_kept() {
        let mut owner = editor();
        owner.helpers = vec![BundleId::new("org.updates.Framework").unwrap()];
        let state = of_folders(&["Caches/org.updates.Framework", "Caches/com.example.Editor"]);

        assert_eq!(
            parts(&state, &[owner], 0, &GRANTED),
            [
                found(FootprintKind::Caches, "Caches/com.example.Editor", None),
                found(FootprintKind::Caches, "Caches/org.updates.Framework", Some(KeptReason::Shared)),
            ]
        );
    }

    #[test]
    fn the_first_reason_in_order_is_told() {
        let state = state(&[("Caches/com.example.Editor", NodeKind::Link)]);

        assert_eq!(
            parts(&state, &[editor(), copy()], 0, &GRANTED),
            [found(FootprintKind::Caches, "Caches/com.example.Editor", Some(KeptReason::Shared))]
        );
    }
}

mod positive {
    use std::path::Path;

    use fresher_core::{BundleId, DiskState, FootprintKind, NodeKind, Timestamp, UninstallChoice};
    use fresher_testing::{FakeKnownFolders, signed_by};

    use super::{
        GRANTED, HOST, TEAM, agent, app, editor, footprint, found, of_folders, parts, state, team, twin, twins,
        with_agents, with_twins,
    };
    use crate::testing::bytes;

    #[test]
    fn a_byhost_plist_is_a_setting() {
        let uuid = format!("Preferences/ByHost/com.example.Editor.{HOST}.plist");
        let lower = format!("Preferences/ByHost/COM.EXAMPLE.EDITOR.{}.PLIST", HOST.to_ascii_lowercase());
        let state = state(&[
            (uuid.as_str(), NodeKind::File),
            (lower.as_str(), NodeKind::File),
            ("Preferences/ByHost/com.example.Editor.0a1b2c3d4e5f.plist", NodeKind::File),
            ("Preferences/com.example.Editor.plist", NodeKind::File),
        ]);

        assert_eq!(
            parts(&state, &[editor()], 0, &GRANTED),
            [
                found(FootprintKind::Settings, "Preferences/com.example.Editor.plist", None),
                found(FootprintKind::Settings, &lower, None),
                found(FootprintKind::Settings, &uuid, None),
                found(FootprintKind::Settings, "Preferences/ByHost/com.example.Editor.0a1b2c3d4e5f.plist", None),
            ]
        );
    }

    #[test]
    fn application_scripts_are_a_container() {
        let state = of_folders(&["Application Scripts/com.example.Editor", "Containers/com.example.Editor"]);

        assert_eq!(
            parts(&state, &[editor()], 0, &GRANTED),
            [
                found(FootprintKind::Container, "Containers/com.example.Editor", None),
                found(FootprintKind::Container, "Application Scripts/com.example.Editor", None),
            ]
        );
    }

    #[test]
    fn an_agent_that_runs_from_the_bundle_is_a_part() {
        let state = state(&[("LaunchAgents/org.updates.agent.plist", NodeKind::File)]);
        let agents = [agent("org.updates.agent.plist", "/Applications/Editor.app/Contents/Library/agent")];

        assert_eq!(
            parts(&state, &[editor()], 0, &with_agents(&agents)),
            [found(FootprintKind::LaunchAgents, "LaunchAgents/org.updates.agent.plist", None)]
        );
    }

    #[test]
    fn an_agent_found_by_name_and_program_is_listed_once() {
        let state = state(&[("LaunchAgents/com.example.Editor.plist", NodeKind::File)]);
        let agents = [agent("com.example.Editor.plist", "/Applications/Editor.app/Contents/MacOS/agent")];

        assert_eq!(
            parts(&state, &[editor()], 0, &with_agents(&agents)),
            [found(FootprintKind::LaunchAgents, "LaunchAgents/com.example.Editor.plist", None)]
        );
    }

    #[test]
    fn an_agent_of_the_older_copy_is_its_own_part() {
        let state = state(&[("LaunchAgents/com.example.Editor.plist", NodeKind::File)]);
        let agents = [agent("com.example.Editor.plist", "/home/Applications/Editor.app/Contents/MacOS/agent")];

        for offered in [false, true] {
            let twin = twin(offered);
            let cx = super::FootprintCx { launch_agents: &agents, ..with_twins(&twin) };
            assert_eq!(
                parts(&state, &twins(), 1, &cx),
                [found(FootprintKind::LaunchAgents, "LaunchAgents/com.example.Editor.plist", None)],
                "offered: {offered}"
            );
        }
    }

    #[test]
    fn an_agent_of_the_older_copy_goes_with_the_carrier_s_everything() {
        let state = state(&[("LaunchAgents/org.tools.agent.plist", NodeKind::File)]);
        let agents = [agent("org.tools.agent.plist", "/home/Applications/Editor.app/Contents/MacOS/agent")];
        let twin = twin(true);
        let cx = super::FootprintCx { launch_agents: &agents, ..with_twins(&twin) };

        let parts = footprint(&state, &FakeKnownFolders::home_layout("/home"), &twins(), 0, &cx);

        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].kind, FootprintKind::LaunchAgents);
        assert_eq!(parts[0].path, Path::new("/home/Library/LaunchAgents/org.tools.agent.plist"));
        assert_eq!(parts[0].kept, None);
        assert!(parts[0].goes_with(UninstallChoice::Everything));
        assert!(!parts[0].goes_with(UninstallChoice::KeepData));
    }

    #[test]
    fn each_place_of_the_table_is_found() {
        let team_folder = format!("Group Containers/{TEAM}.editor");
        let state = state(&[
            ("Caches/com.example.Editor", NodeKind::Folder),
            ("Logs/com.example.Editor", NodeKind::Folder),
            ("Saved Application State/com.example.Editor.savedState", NodeKind::Folder),
            ("LaunchAgents/com.example.Editor.plist", NodeKind::File),
            ("HTTPStorages/com.example.Editor", NodeKind::Folder),
            ("HTTPStorages/com.example.Editor.binarycookies", NodeKind::File),
            ("WebKit/com.example.Editor", NodeKind::Folder),
            ("Cookies/com.example.Editor.binarycookies", NodeKind::File),
            ("Preferences/com.example.Editor.plist", NodeKind::File),
            ("Application Support/com.example.Editor", NodeKind::Folder),
            ("Containers/com.example.Editor", NodeKind::Folder),
            (team_folder.as_str(), NodeKind::Folder),
            ("Caches/com.example.Other", NodeKind::Folder),
        ]);

        let part = |kind, path: &str| found(kind, path, None);
        assert_eq!(
            parts(&state, &[team(editor())], 0, &GRANTED),
            [
                part(FootprintKind::Caches, "Caches/com.example.Editor"),
                part(FootprintKind::Logs, "Logs/com.example.Editor"),
                part(FootprintKind::SavedState, "Saved Application State/com.example.Editor.savedState"),
                part(FootprintKind::LaunchAgents, "LaunchAgents/com.example.Editor.plist"),
                part(FootprintKind::WebData, "HTTPStorages/com.example.Editor"),
                part(FootprintKind::WebData, "HTTPStorages/com.example.Editor.binarycookies"),
                part(FootprintKind::WebData, "WebKit/com.example.Editor"),
                part(FootprintKind::WebData, "Cookies/com.example.Editor.binarycookies"),
                part(FootprintKind::Settings, "Preferences/com.example.Editor.plist"),
                part(FootprintKind::Support, "Application Support/com.example.Editor"),
                part(FootprintKind::Container, "Containers/com.example.Editor"),
                part(FootprintKind::GroupContainer, &team_folder),
            ]
        );
    }

    #[test]
    fn a_launch_agent_with_a_dotted_name_is_found() {
        let state = state(&[
            ("LaunchAgents/com.example.Editor.updater.plist", NodeKind::File),
            ("LaunchAgents/COM.EXAMPLE.EDITOR.PLIST", NodeKind::File),
        ]);

        assert_eq!(
            parts(&state, &[editor()], 0, &GRANTED),
            [
                found(FootprintKind::LaunchAgents, "LaunchAgents/COM.EXAMPLE.EDITOR.PLIST", None),
                found(FootprintKind::LaunchAgents, "LaunchAgents/com.example.Editor.updater.plist", None),
            ]
        );
    }

    #[test]
    fn a_group_container_of_the_app_s_own_team_is_found() {
        let folder = format!("Group Containers/{TEAM}.com.example.shared");
        let state = state(&[(folder.as_str(), NodeKind::Folder)]);
        let other_team = signed_by(app("com.example.Viewer", "Viewer"), "ZYXWV98765").unwrap();

        assert_eq!(
            parts(&state, &[team(editor()), other_team], 0, &GRANTED),
            [found(FootprintKind::GroupContainer, &folder, None)]
        );
    }

    #[test]
    fn a_copy_of_the_same_team_is_not_another_app_of_the_team() {
        let team_folder = format!("Group Containers/{TEAM}.editor");
        let state = of_folders(&["Caches/com.example.Editor", &team_folder]);

        assert_eq!(
            parts(&state, &twins(), 0, &with_twins(&twin(true))),
            [
                found(FootprintKind::Caches, "Caches/com.example.Editor", None),
                found(FootprintKind::GroupContainer, &team_folder, None),
            ]
        );
    }

    #[test]
    fn a_helper_s_own_folder_is_its_app_s() {
        let mut owner = editor();
        owner.helpers = vec![BundleId::new("com.example.Editor.Helper").unwrap()];
        let state = state(&[
            ("Caches/com.example.Editor.Helper", NodeKind::Folder),
            ("Preferences/com.example.Editor.Helper.plist", NodeKind::File),
        ]);

        assert_eq!(
            parts(&state, &[owner], 0, &GRANTED),
            [
                found(FootprintKind::Caches, "Caches/com.example.Editor.Helper", None),
                found(FootprintKind::Settings, "Preferences/com.example.Editor.Helper.plist", None),
            ]
        );
    }

    #[test]
    fn a_part_carries_its_node_sizes_and_change() {
        let path = Path::new("/home/Library/Caches/com.example.Editor");
        let state =
            state(&[("Caches/com.example.Editor", NodeKind::Folder)]).with_modified(path, Timestamp::from_secs(42));

        let parts = footprint(&state, &FakeKnownFolders::home_layout("/home"), &[editor()], 0, &GRANTED);

        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].path, path);
        assert_eq!(parts[0].sizes, bytes(1));
        assert_eq!(parts[0].modified, Some(Timestamp::from_secs(42)));
        assert_eq!(Some(parts[0].node), state.find(path));
    }
}
