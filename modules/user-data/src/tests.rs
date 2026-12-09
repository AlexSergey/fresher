//! The module over fixture homes walked by the reference walk: a holder's folders sized from the walk's tree, each
//! file's space on the disk stated (`allocated`), so gigabytes cost no disk.

use std::path::PathBuf;

use fresher_core::{Insight, InsightSection};
use fresher_testing::{FIXTURE_NOW, FixtureTree, ModuleRun, Ports, run_module};

use crate::UserDataModule;

const GIB: u64 = 1 << 30;

/// A file of the home at `path` that takes `bytes` on the disk (a sparse file, its space stated).
fn file(path: &str, bytes: u64) -> String {
    format!("[[file]]\npath = \"{path}\"\nsize = {bytes}\nallocated = {bytes}\n")
}

/// The home of `files` scanned whole, the folders `avoid` (relative to it) not opened.
fn scan(files: &[String], avoid: &[&str]) -> ModuleRun {
    let tree = FixtureTree::from_toml_str(&files.concat()).unwrap();
    let ports = Ports { avoid: avoid.iter().map(PathBuf::from).collect(), ..Ports::at(FIXTURE_NOW) };
    run_module(&UserDataModule::new().unwrap(), &tree, &ports).unwrap()
}

/// Each insight as its identity and size.
fn described(run: &ModuleRun) -> Vec<(&str, u64)> {
    run.insights.iter().map(|insight| (insight.identity(), insight.size().bytes())).collect()
}

fn the(run: &ModuleRun, identity: &str) -> Insight {
    run.insights.iter().find(|insight| insight.identity() == identity).unwrap().clone()
}

/// A home with all three holders over the floor.
fn every_holder() -> Vec<String> {
    vec![
        file("Pictures/Photos Library.photoslibrary/originals/0/a.heic", 2 * GIB),
        file("Library/Mail/V10/1A2B/INBOX.mbox/Attachments/1/a.pdf", 2 * GIB),
        file("Library/Messages/Attachments/ab/00/a.mov", 2 * GIB),
    ]
}

mod negative {
    use std::path::Path;

    use fresher_core::{ByteSize, Sizes, Subtree};

    use super::{GIB, described, every_holder, file, scan};
    use crate::places::{is_mail_version, size};

    #[test]
    fn nothing_under_the_floor() {
        let run = scan(
            &[
                file("Pictures/Photos Library.photoslibrary/originals/a.heic", GIB - 1),
                file("Library/Mail/V10/1A2B/INBOX.mbox/a.emlx", GIB / 2),
                file("Library/Mail/V9/1A2B/INBOX.mbox/a.emlx", GIB / 2 - 1),
                file("Library/Messages/Attachments/ab/a.mov", GIB - 1),
            ],
            &[],
        );

        assert_eq!(described(&run), []);
    }

    #[test]
    fn an_unread_folder_is_not_described() {
        let mut files = every_holder();
        files.push(file("Library/Mail/V9/1A2B/a.emlx", 4096));
        files.push(file("Pictures/Photos Library.photoslibrary/database/a.db", 4096));
        files.push(file("Library/Messages/Attachments/cd/a.jpg", 4096));

        let run = scan(
            &files,
            &[
                "Pictures/Photos Library.photoslibrary/database",
                "Library/Mail/V9/1A2B",
                "Library/Messages/Attachments/cd",
            ],
        );

        assert_eq!(described(&run), []);
    }

    #[test]
    fn a_mail_folder_not_named_v_is_ignored() {
        let names = ["MailData", "V", "v10", "Vx", "V10.backup", "V1a"];
        let files: Vec<String> =
            names.iter().map(|name| file(&format!("Library/Mail/{name}/a.emlx"), 2 * GIB)).collect();

        let run = scan(&files, &[]);

        assert_eq!(described(&run), []);
        for name in names {
            assert!(!is_mail_version(name), "{name}");
        }
    }

    #[test]
    fn a_file_named_like_a_library_is_ignored() {
        let run = scan(
            &[
                file("Pictures/Old.photoslibrary", 2 * GIB),
                file("Pictures/Photos/a.heic", 2 * GIB),
                file("Pictures/.photoslibrary/a.heic", 2 * GIB),
                file("Library/Messages/Attachments.zip", 2 * GIB),
                file("Library/Messages/chat.db", 2 * GIB),
                file("Library/Mail/V10", 2 * GIB),
            ],
            &[],
        );

        assert_eq!(described(&run), []);
    }

    #[test]
    fn it_never_offers_or_leaves_out() {
        let run = scan(&every_holder(), &[]);

        assert_eq!(run.insights.len(), 3);
        assert_eq!(run.findings, []);
        assert_eq!(run.left_out, []);
    }

    #[test]
    fn no_folder_or_one_the_walk_did_not_read_whole_has_no_size() {
        let seen = |complete| Subtree {
            sizes: Sizes::complete(ByteSize::new(2 * GIB), ByteSize::new(2 * GIB)),
            newest: None,
            newest_file: None,
            complete,
        };
        let (a, b) = (Path::new("/a"), Path::new("/b"));

        assert_eq!(size(&[], |_| Some(seen(true))), None);
        assert_eq!(size(&[a, b], |folder| (folder == a).then(|| seen(true))), None);
        assert_eq!(size(&[a, b], |folder| Some(seen(folder == a))), None);
    }
}

mod positive {
    use super::{GIB, Insight, InsightSection, described, every_holder, file, scan, the};
    use crate::places::is_mail_version;

    #[test]
    fn a_large_library_is_a_holder_with_its_place() {
        let bytes = 1_100_000_000;
        let run = scan(&[file("Pictures/Photos Library.photoslibrary/originals/0/a.heic", bytes)], &[]);

        let library = the(&run, "photos-library");

        assert_eq!(described(&run), [("photos-library", bytes)]);
        assert_eq!(library.section(), InsightSection::Holder);
        assert_eq!(library.place().unwrap().key().as_str(), "user-data.photos-library.place");
        assert_eq!(library.title().key().as_str(), "user-data.photos-library.title");
        assert_eq!(library.summary().key().as_str(), "user-data.photos-library.summary");
        let figures: Vec<(&str, u64)> =
            library.figures().iter().map(|figure| (figure.label.key().as_str(), figure.size.bytes())).collect();
        assert_eq!(figures, [("user-data.figure.size", bytes)]);
        assert_eq!(library.parts(), []);
        assert_eq!(library.notes(), []);
    }

    #[test]
    fn a_holder_at_the_floor_is_described() {
        let run = scan(&[file("Library/Messages/Attachments/ab/a.mov", GIB)], &[]);

        assert_eq!(described(&run), [("messages-attachments", GIB)]);
    }

    #[test]
    fn mail_versions_add_up() {
        let run = scan(
            &[
                file("Library/Mail/V10/1A2B/INBOX.mbox/Attachments/1/a.pdf", 300 << 20),
                file("Library/Mail/V10/3C4D/INBOX.mbox/Messages/1.emlx", 300 << 20),
                file("Library/Mail/V10/MailData/Envelope Index", 100 << 20),
                file("Library/Mail/V9/5E6F/INBOX.mbox/Attachments/2/b.zip", 400 << 20),
                file("Library/Mail/MailData/old.bin", 2 * GIB),
            ],
            &[],
        );

        assert_eq!(described(&run), [("mail", 1100 << 20)]);
        assert_eq!(the(&run, "mail").place().unwrap().key().as_str(), "user-data.mail.place");
    }

    #[test]
    fn messages_attachments_are_a_holder() {
        let run = scan(
            &[
                file("Library/Messages/Attachments/ab/00/a.mov", GIB),
                file("Library/Messages/Attachments/cd/01/b.jpg", 200 << 20),
                file("Library/Messages/chat.db", 2 * GIB),
            ],
            &[],
        );

        let attachments = the(&run, "messages-attachments");

        assert_eq!(described(&run), [("messages-attachments", GIB + (200 << 20))]);
        assert_eq!(attachments.section(), InsightSection::Holder);
        assert_eq!(attachments.place().unwrap().key().as_str(), "user-data.messages-attachments.place");
    }

    #[test]
    fn the_holders_are_described_in_their_order() {
        let run = scan(&every_holder(), &[]);

        let identities: Vec<&str> = run.insights.iter().map(Insight::identity).collect();
        assert_eq!(identities, ["photos-library", "mail", "messages-attachments"]);
        assert!(run.insights.iter().all(|insight| insight.section() == InsightSection::Holder));
    }

    #[test]
    fn a_mail_version_is_a_v_and_digits() {
        for name in ["V2", "V10", "V123"] {
            assert!(is_mail_version(name), "{name}");
        }
    }
}
