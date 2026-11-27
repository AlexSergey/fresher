//! Where an app keeps its files outside its bundle: one row per place, each a known folder (or one folder below it)
//! whose first-level children are named after the app's bundle id.

use fresher_core::{Claim, FootprintKind, Interest, KnownFolder, Pattern};

/// How a child of a place is named after an app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NameShape {
    /// `<id>`.
    Id,
    /// `<id><suffix>`.
    IdWithSuffix(&'static str),
    /// `<id><suffix>` or `<id>.<more><suffix>`.
    IdDotted(&'static str),
    /// `<id>.<host id><suffix>`, the host id a UUID (`8-4-4-4-12` hex digits) or the 12 hex digits of the older form.
    IdThenHost(&'static str),
    /// `<team id>.<anything>`.
    TeamPrefixed,
}

/// One place of an app's footprint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Place {
    pub(crate) kind: FootprintKind,
    pub(crate) folder: KnownFolder,
    /// The folders below `folder`, in order, that hold the children.
    pub(crate) under: &'static [&'static str],
    pub(crate) name: NameShape,
}

const fn place(kind: FootprintKind, folder: KnownFolder, under: &'static [&'static str], name: NameShape) -> Place {
    Place { kind, folder, under, name }
}

/// Every place of an app's footprint but its bundle, in the order an app's page lists them.
pub(crate) const PLACES: &[Place] = &[
    place(FootprintKind::Caches, KnownFolder::AppCaches, &[], NameShape::Id),
    place(FootprintKind::Logs, KnownFolder::Logs, &[], NameShape::Id),
    place(FootprintKind::SavedState, KnownFolder::SavedState, &[], NameShape::IdWithSuffix(".savedState")),
    place(FootprintKind::LaunchAgents, KnownFolder::Library, &["LaunchAgents"], NameShape::IdDotted(".plist")),
    place(FootprintKind::WebData, KnownFolder::Library, &["HTTPStorages"], NameShape::Id),
    place(FootprintKind::WebData, KnownFolder::Library, &["HTTPStorages"], NameShape::IdWithSuffix(".binarycookies")),
    place(FootprintKind::WebData, KnownFolder::Library, &["WebKit"], NameShape::Id),
    place(FootprintKind::WebData, KnownFolder::Library, &["Cookies"], NameShape::IdWithSuffix(".binarycookies")),
    place(FootprintKind::Settings, KnownFolder::Preferences, &[], NameShape::IdWithSuffix(".plist")),
    place(FootprintKind::Settings, KnownFolder::Preferences, &["ByHost"], NameShape::IdThenHost(".plist")),
    place(FootprintKind::Support, KnownFolder::AppSupport, &[], NameShape::Id),
    place(FootprintKind::Container, KnownFolder::Containers, &[], NameShape::Id),
    place(FootprintKind::Container, KnownFolder::Library, &["Application Scripts"], NameShape::Id),
    place(FootprintKind::GroupContainer, KnownFolder::GroupContainers, &[], NameShape::TeamPrefixed),
];

/// The places whose direct children are an app's files (a settings plist, a launch agent, a cookie file), mostly of a
/// few KiB: the walk keeps every child there as a node, as it folds a small file no interest names.
const FILE_PLACES: [(KnownFolder, &str); 5] = [
    (KnownFolder::Preferences, "*"),
    (KnownFolder::Preferences, "ByHost/*"),
    (KnownFolder::Library, "LaunchAgents/*"),
    (KnownFolder::Library, "HTTPStorages/*"),
    (KnownFolder::Library, "Cookies/*"),
];

/// The interests the apps view adds to the walk, owned by `ModuleId::apps()`: an item claim of each child of its file
/// places, so a small file there is a node an app's footprint can find. They claim nothing: their matches are
/// dropped.
pub(crate) fn file_interests() -> Vec<Interest> {
    let interest = |(folder, path): (KnownFolder, &str)| {
        Interest::new(Pattern::Under(folder, path.into()), Claim::Item, Vec::new())
    };
    // A place whose interest fails is dropped here; `every_file_place_is_an_interest_of_the_walk` guards that none is.
    FILE_PLACES.into_iter().filter_map(|place| interest(place).ok()).collect()
}

#[cfg(test)]
mod tests {
    mod negative {
        use fresher_core::FootprintKind;

        use super::super::PLACES;

        #[test]
        fn the_bundle_and_another_copy_have_no_place_of_their_own() {
            assert!(PLACES.iter().all(|place| !matches!(place.kind, FootprintKind::Bundle | FootprintKind::OtherCopy)));
        }
    }

    mod positive {
        use fresher_core::FootprintKind;

        use super::super::{FILE_PLACES, PLACES, file_interests};

        #[test]
        fn every_file_place_is_an_interest_of_the_walk() {
            assert_eq!(file_interests().len(), FILE_PLACES.len());
        }

        #[test]
        fn every_kind_but_the_bundles_has_a_place_in_the_kinds_order() {
            let mut kinds: Vec<FootprintKind> = PLACES.iter().map(|place| place.kind).collect();
            kinds.dedup();

            let expected: Vec<FootprintKind> = FootprintKind::ALL
                .into_iter()
                .filter(|&kind| !matches!(kind, FootprintKind::Bundle | FootprintKind::OtherCopy))
                .collect();
            assert_eq!(kinds, expected);
        }
    }
}
