//! A read-only diagnostic of the ai-assistants module on this Mac, run by hand: `cargo nextest run -p fresher-e2e
//! --test ai_assistants_this_mac --run-ignored only --no-capture`. It walks only `~/.claude` with the reference walk,
//! hands the matches to the real module with the real process table (`MacRunningApps`), and prints counts only: no
//! path, no session id. It writes nothing and removes nothing; the module reads two fields of each running session's
//! file and never a transcript.

#[cfg(test)]
mod diagnostic {
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use std::sync::Arc;

    use fresher_core::{
        CancelToken, DiskWalk, FindingSink, InterestSet, LeftOutItem, Match, Module, ModuleContext, NewFinding,
        PlaceSeen, RunningApps, SettingsSchema, StoredSettings, SystemFacts, SystemPorts, WalkMode, WalkRequest,
        WorkingFolder,
    };
    use fresher_module_ai_assistants::AiAssistantsModule;
    use fresher_system::{MacRunningApps, SystemClock};
    use fresher_testing::{
        DiskFiles, FakeCommandRunner, FakeInstallRecords, FakeInstalledApps, FakeKnownFolders, NaiveWalk,
    };

    /// The assistant's process names of the shipped table.
    const NAMES: [&str; 2] = ["claude", "claude.exe"];

    #[derive(Default)]
    struct Counts {
        findings: usize,
        left_out: BTreeMap<String, usize>,
    }

    impl FindingSink for Counts {
        fn push(&mut self, _: NewFinding) {
            self.findings += 1;
        }

        fn left_out(&mut self, item: LeftOutItem) {
            *self
                .left_out
                .entry(item.reason.as_str().trim_start_matches("ai-assistants.left-out.").into())
                .or_default() += 1;
        }
    }

    /// What the process table says to the module's rule, by count: the processes it may take for an assistant and
    /// what their working folders answer.
    fn processes() -> String {
        let running = MacRunningApps::new();
        let Ok(processes) = running.processes() else { return "the process table could not be listed".into() };
        let possible: Vec<u32> = processes
            .iter()
            .filter(|process| process.name.as_deref().is_none_or(|name| NAMES.contains(&name)))
            .map(|process| process.pid)
            .collect();
        let unnamed = processes.iter().filter(|process| process.name.is_none()).count();
        let (mut at, mut other, mut unknown) = (0, 0, 0);
        for pid in &possible {
            match running.working_folder(*pid) {
                WorkingFolder::At(_) => at += 1,
                WorkingFolder::OtherUser => other += 1,
                WorkingFolder::Unknown => unknown += 1,
            }
        }
        format!(
            "processes={} possible-assistants={} (unnamed={unnamed}) folders: at={at} other-user={other} unknown={unknown}",
            processes.len(),
            possible.len()
        )
    }

    #[test]
    #[ignore = "reads this Mac's ~/.claude and process table; run by hand"]
    fn the_module_on_this_mac() {
        let home = PathBuf::from(std::env::var_os("HOME").unwrap());
        let module = AiAssistantsModule::new().unwrap();
        let id = module.descriptor().id();
        let settings =
            SettingsSchema::new([module.descriptor()]).unwrap().resolve(&StoredSettings::default()).module(id);
        let known = FakeKnownFolders::home_layout(&home);
        let system = SystemFacts::new(&SystemPorts {
            known_folders: Arc::new(known.clone()),
            apps: Arc::new(FakeInstalledApps::new(vec![])),
            running: Arc::new(MacRunningApps::new()),
            installs: Arc::new(FakeInstallRecords::default()),
            files: Arc::new(DiskFiles),
        });
        let (clock, commands, cancel) = (SystemClock, FakeCommandRunner::default(), CancelToken::new());
        let cx = ModuleContext::new(&clock, &commands, &system, &settings, &cancel);
        let mut interests = InterestSet::new();
        interests.add(id, module.interests());
        let mut counts = Counts::default();
        let mut on_match = |mut matched: Match| {
            if let Some((_, local)) = interests.owner(matched.interest) {
                matched.interest = local;
            }
            module.on_match(&matched, &cx, &mut counts).unwrap();
        };
        let roots = [home.join(".claude")];
        let request =
            WalkRequest { roots: &roots, interests: &interests, avoid: &[], places: &[], mode: WalkMode::Full };
        let walk = Arc::new(NaiveWalk::new(&home).with_known_folders(known));
        let summary = walk.walk(&request, &cancel, &mut on_match, &mut |_| {}).unwrap();
        let mut places = vec![PlaceSeen::Unknown; module.interests().len()];
        for (&interest, &seen) in &summary.places {
            if let Some(slot) = interests.owner(interest).and_then(|(_, local)| places.get_mut(local)) {
                *slot = seen;
            }
        }
        system.set_walk(walk);
        let cx = cx.with_places(&places);
        let cx = if summary.is_complete() { cx.complete_walk() } else { cx };
        module.finish(&cx, &mut counts).unwrap();

        let cannot_tell = counts.left_out.contains_key("cannot-tell");
        let answer = if cannot_tell { "CannotTell" } else { "Known" };
        let registry: Vec<String> = places.iter().map(|seen| format!("{seen:?}")).collect();
        eprintln!("DIAGNOSTIC live={answer}");
        eprintln!("DIAGNOSTIC open-sessions(left out open)={}", counts.left_out.get("open").copied().unwrap_or(0));
        eprintln!("DIAGNOSTIC offered={} left-out={:?}", counts.findings, counts.left_out);
        eprintln!("DIAGNOSTIC places-seen={registry:?}");
        eprintln!("DIAGNOSTIC {}", processes());
        assert!(!cannot_tell, "the module could not tell what the assistant works on");
    }
}
