//! The `device-backups` module checked through the module kit: the category contract and its catalogue file, the use
//! of its texts and left-out reasons over every fixture home, and its removals.

use std::path::Path;

use fresher_testing::{Catalogue, ModuleRun, assert_module_contract, left_out_kinds};

#[cfg(test)]
mod homes;
#[cfg(test)]
mod support;

use crate::homes::{HOMES, ports, run};
use crate::support::device_backups as module;

/// The run of every fixture home.
fn every_run() -> Vec<ModuleRun> {
    HOMES.into_iter().map(|home| run(home, &ports()).1).collect()
}

mod negative {
    use super::*;

    #[test]
    fn nothing_is_kept_for_good_but_what_a_program_uses() {
        let kinds = left_out_kinds(&module());

        assert_eq!(kinds.kept, ["special"]);
        assert_eq!(kinds.needs_administrator, ["not-yours"]);
    }

    #[test]
    fn no_removal_names_a_path_the_walk_did_not_match() {
        assert_eq!(fresher_testing::check_removals_matched(&every_run()), []);
    }
}

mod positive {
    use std::collections::BTreeSet;

    use fresher_core::{Module as _, TextKey};
    use fresher_testing::assert_texts_used;

    use super::*;

    #[test]
    fn the_device_backups_module_passes_the_contract() {
        let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/categories");

        assert_module_contract(&module(), &Catalogue::Required(docs));
    }

    #[test]
    fn a_recent_backup_and_one_that_cannot_be_told_are_the_other_reasons() {
        let kinds = left_out_kinds(&module());

        assert_eq!(kinds.recent, ["recent"]);
        assert_eq!(kinds.needs_step, ["cannot-tell"]);
    }

    #[test]
    fn every_device_backups_text_is_used() {
        assert_texts_used(&module(), &every_run());
    }

    #[test]
    fn every_declared_left_out_reason_is_given_by_a_fixture_run() {
        let module = module();
        let declared: BTreeSet<&str> = module.descriptor().problems().iter().map(TextKey::as_str).collect();

        let runs = every_run();

        let given: BTreeSet<&str> =
            runs.iter().flat_map(|run| &run.left_out).map(|item| item.reason.as_str()).collect();
        assert_eq!(given, declared);
    }
}
