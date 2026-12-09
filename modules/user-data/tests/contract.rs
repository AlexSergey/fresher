//! The `user-data` module checked through the module kit: the contract of a module without a category, the use of its
//! texts over runs that describe every holder and none, and that it never offers, leaves out or removes anything.

use fresher_testing::{FIXTURE_NOW, FixtureTree, ModuleRun, Ports, run_module};

use fresher_module_user_data::UserDataModule;

/// A home with every holder over 1 GiB, each file's space on the disk stated (sparse, so it costs no disk), and a home
/// with each holder under it.
const HOMES: [&str; 2] = [
    "[[file]]\npath = \"Pictures/Photos Library.photoslibrary/originals/0/a.heic\"\nsize = 2147483648\nallocated = 2147483648\n\
     [[file]]\npath = \"Library/Mail/V10/1A2B/INBOX.mbox/Attachments/1/a.pdf\"\nsize = 2147483648\nallocated = 2147483648\n\
     [[file]]\npath = \"Library/Messages/Attachments/ab/00/a.mov\"\nsize = 2147483648\nallocated = 2147483648\n",
    "[[file]]\npath = \"Pictures/Photos Library.photoslibrary/originals/0/a.heic\"\nsize = 4096\nallocated = 4096\n\
     [[file]]\npath = \"Library/Mail/V10/1A2B/INBOX.mbox/a.emlx\"\nsize = 4096\nallocated = 4096\n\
     [[file]]\npath = \"Library/Messages/Attachments/ab/00/a.mov\"\nsize = 4096\nallocated = 4096\n",
];

#[cfg(test)]
fn every_run() -> Vec<ModuleRun> {
    HOMES
        .iter()
        .map(|home| {
            let tree = FixtureTree::from_toml_str(home).unwrap();
            run_module(&UserDataModule::new().unwrap(), &tree, &Ports::at(FIXTURE_NOW)).unwrap()
        })
        .collect()
}

mod negative {
    use fresher_testing::check_removals_matched;

    use crate::every_run;

    #[test]
    fn the_module_offers_leaves_out_and_removes_nothing() {
        let runs = every_run();

        assert_eq!(check_removals_matched(&runs), []);
        for run in &runs {
            assert_eq!(run.findings, []);
            assert_eq!(run.left_out, []);
        }
        assert_eq!(runs[1].insights, []);
    }
}

mod positive {
    use std::path::Path;

    use fresher_testing::{Catalogue, assert_module_contract, assert_texts_used};

    use fresher_module_user_data::UserDataModule;

    use crate::every_run;

    #[test]
    fn the_user_data_module_passes_the_contract() {
        let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/categories");

        assert_module_contract(&UserDataModule::new().unwrap(), &Catalogue::Required(docs));
    }

    #[test]
    fn every_user_data_text_is_used() {
        let runs = every_run();

        assert_eq!(runs[0].insights.len(), 3);
        assert_texts_used(&UserDataModule::new().unwrap(), &runs);
    }
}
