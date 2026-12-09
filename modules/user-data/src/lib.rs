//! The `user-data` module: the user's own data that takes the most space, described with the place in macOS where the
//! user makes it smaller, and never offered.
//!
//! It looks at three places: the Photos libraries in `~/Pictures`, Mail's `V<digits>` folders in `~/Library/Mail` and
//! Messages' `~/Library/Messages/Attachments`. Each folder is matched as an item, so the walk goes on inside it and
//! the Largest screen, the storage map and every other module still see what it holds. In `finish` each holder is
//! sized from what the walk summed below its folders (`SystemFacts::subtree`), never by opening a file, and described
//! as a holder's insight only when every folder of it was read in full and they take at least 1 GiB together. Without
//! Full Disk Access Mail and Messages are not read, so nothing of them is described; the scan's coverage says why. It
//! reports no finding and no left-out, has no category and removes nothing.

#![forbid(unsafe_code)]

mod places;

use fresher_core::{
    ByteSize, DescriptorError, Figure, FindingSink, IdError, Insight, InsightError, Interest, InterestError, Locales,
    Match, Module, ModuleContext, ModuleDescriptor, ModuleError, ModuleGroup, ModuleId, Text, TextKey, TextKeyError,
};

use crate::places::{Gathered, HOLDER_FLOOR, Holder, size};

/// Why the `user-data` module could not be built (a bug in its own constants).
#[derive(Clone, Debug, thiserror::Error, PartialEq, Eq)]
pub enum UserDataError {
    #[error(transparent)]
    Id(#[from] IdError),
    #[error(transparent)]
    Descriptor(#[from] DescriptorError),
    #[error(transparent)]
    Interest(#[from] InterestError),
}

/// The `user-data` module.
#[derive(Debug)]
pub struct UserDataModule {
    descriptor: ModuleDescriptor,
    /// One per holder, in the order of `Holder::ALL`.
    interests: Vec<Interest>,
    /// The holders' folders the walk of the scan matched, waiting for its `finish`.
    gathered: Gathered,
}

impl UserDataModule {
    /// The module in the group of the user's files, with no category, no setting beyond its switch and no problem.
    ///
    /// # Errors
    ///
    /// A [`UserDataError`] when one of its own constants is invalid: a bug, which its tests catch.
    pub fn new() -> Result<Self, UserDataError> {
        let id = ModuleId::new("user-data")?;
        let locales = Locales { en: include_str!("../locales/en.json") };
        let descriptor = ModuleDescriptor::new(id, ModuleGroup::Files, Vec::new(), Vec::new(), locales)?;
        let interests = Holder::ALL.into_iter().map(Holder::interest).collect::<Result<_, _>>()?;
        Ok(Self { descriptor, interests, gathered: Gathered::default() })
    }
}

impl Module for UserDataModule {
    fn descriptor(&self) -> &ModuleDescriptor {
        &self.descriptor
    }

    fn interests(&self) -> &[Interest] {
        &self.interests
    }

    /// Keeps a holder's folder for the scan's `finish`; anything else at its places is not one.
    fn on_match(&self, matched: &Match, cx: &ModuleContext<'_>, _: &mut dyn FindingSink) -> Result<(), ModuleError> {
        if let Some(holder) = Holder::of_interest(matched.interest)
            && holder.takes(&matched.path, matched.kind)
        {
            self.gathered.add(cx.cancel(), holder, matched.path.clone());
        }
        Ok(())
    }

    /// Describes each holder whose folders the walk read in full and that takes at least 1 GiB, in the order of
    /// `Holder::ALL`. It never pushes a finding or a left-out.
    fn finish(&self, cx: &ModuleContext<'_>, out: &mut dyn FindingSink) -> Result<(), ModuleError> {
        let seen = self.gathered.take(cx.cancel());
        for holder in Holder::ALL {
            if cx.cancel().is_cancelled() {
                return Err(ModuleError::Cancelled);
            }
            let folders: Vec<_> = seen.iter().filter(|(of, _)| *of == holder).map(|(_, path)| path.as_path()).collect();
            let Some(taken) = size(&folders, |folder| cx.system().subtree(folder)) else { continue };
            if taken < HOLDER_FLOOR {
                continue;
            }
            // An insight that cannot be built is a bug in the module's own keys, which its tests catch: it is skipped.
            if let Ok(insight) = insight(holder, taken) {
                out.describe(insight);
            }
        }
        Ok(())
    }
}

/// Why a holder's insight could not be built: only a bug in the module's own keys, which its tests catch.
#[derive(Clone, Debug, thiserror::Error, PartialEq, Eq)]
enum ReportError {
    #[error(transparent)]
    Insight(#[from] InsightError),
    #[error(transparent)]
    Key(#[from] TextKeyError),
}

/// The insight of `holder`, which takes `taken` on the disk: its title, what it is, one figure and the place where
/// the user makes it smaller.
fn insight(holder: Holder, taken: ByteSize) -> Result<Insight, ReportError> {
    let text = |key: &str| TextKey::new(key).map(Text::new);
    let own = |field: &str| text(&format!("user-data.{}.{field}", holder.identity()));
    let figures = vec![Figure { label: text("user-data.figure.size")?, size: taken }];
    let insight = Insight::new(holder.identity(), own("title")?, own("summary")?, figures, Vec::new(), Vec::new())?;
    Ok(insight.with_size(taken).holder(own("place")?))
}

#[cfg(test)]
mod tests;
