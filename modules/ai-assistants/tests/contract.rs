//! The `ai-assistants` module checked through the module kit: the category contract and its catalogue files, the use
//! of its texts and left-out reasons, and its removals.

#[cfg(test)]
mod support;

use fresher_testing::ModuleRun;

use crate::support::{
    busy, kept, linked, linked_in_use, never, old, old_in_use, old_no_processes, old_unknown_folder, recent,
};

/// The run of every fixture home, the old one by what the processes say.
fn every_run() -> Vec<ModuleRun> {
    let runs = [
        never(),
        recent(),
        old(),
        old_unknown_folder(),
        old_no_processes(),
        old_in_use(),
        busy(),
        kept(),
        linked(),
        linked_in_use(),
    ];
    runs.into_iter().map(|(_, run)| run).collect()
}

mod negative {
    use fresher_testing::left_out_kinds;

    use crate::support::ai_assistants;

    #[test]
    fn what_only_passes_is_never_kept_for_good() {
        let kinds = left_out_kinds(&ai_assistants());

        assert_eq!(kinds.recent, ["recent"]);
        assert_eq!(kinds.needs_step, ["cannot-tell"]);
    }
}

mod positive {
    use std::collections::BTreeSet;
    use std::path::Path;

    use fresher_core::{Module as _, TextKey};
    use fresher_testing::{Catalogue, assert_module_contract, assert_texts_used, check_removals_matched};

    use crate::every_run;
    use crate::support::ai_assistants;

    #[test]
    fn the_ai_assistants_module_passes_the_contract() {
        let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/categories");

        assert_module_contract(&ai_assistants(), &Catalogue::Required(docs));
    }

    #[test]
    fn every_ai_assistants_text_is_used() {
        assert_texts_used(&ai_assistants(), &every_run());
    }

    #[test]
    fn every_declared_left_out_reason_is_given_by_a_fixture_run() {
        let module = ai_assistants();
        let declared: BTreeSet<&str> = module.descriptor().problems().iter().map(TextKey::as_str).collect();

        let runs = every_run();

        let given: BTreeSet<&str> =
            runs.iter().flat_map(|run| &run.left_out).map(|item| item.reason.as_str()).collect();
        assert_eq!(given, declared);
        assert_eq!(declared.len(), 4);
    }

    #[test]
    fn every_path_removal_names_a_matched_path() {
        assert_eq!(check_removals_matched(&every_run()), []);
    }

    #[test]
    fn only_what_is_in_it_or_not_the_users_is_kept_for_good() {
        assert_eq!(fresher_testing::left_out_kinds(&ai_assistants()).kept, ["special"]);
        assert_eq!(fresher_testing::left_out_kinds(&ai_assistants()).needs_administrator, ["not-yours"]);
    }
}
