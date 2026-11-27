//! An app's page: every file of its footprint, what each uninstall choice takes, and its categories on Scan.

use fresher_core::{
    Access, AppDetail, AppOffer, AppSummary, CategoryId, ChoiceView, FootprintItem, FootprintKind, HighLevel,
    InstalledApp, KeptReason, PartSizes, Sizes, UninstallChoice, uninstall_category,
};

use super::list::{Listed, by_kind};
use crate::results::add;

/// The page of `listed`, `app`'s row told as `summary`; `categories` are the categories of the findings on Scan that
/// belong to the app, in the registry's order. An app offered for uninstall carries the line about App Management
/// in state `management`; one not offered carries none. The items and choices are those `high` offers: while High is
/// withheld, no item of a High kind and no `Everything`. The copy macOS opens lists each other copy's bundle after its
/// own when they go with its `Everything`; another copy lists none of the data the copies share, and its one choice is
/// removing only this copy.
pub(crate) fn detail(
    listed: &Listed,
    app: &InstalledApp,
    summary: AppSummary,
    categories: Vec<CategoryId>,
    management: Access,
    high: HighLevel,
) -> AppDetail {
    let notice = match summary.offer {
        AppOffer::Offered => AppDetail::management_notice(management),
        AppOffer::NotOffered { .. } => None,
    };
    let other_copy = listed.other_copy.is_some();
    let bundle = FootprintItem::new(FootprintKind::Bundle, app.path.clone(), listed.bundle, None);
    let copies = listed
        .copies
        .iter()
        .map(|copy| FootprintItem::new(FootprintKind::OtherCopy, copy.path.clone(), copy.sizes, None));
    let parts =
        listed.parts.iter().filter(|part| !other_copy || part.kept != Some(KeptReason::SharedWithCopy)).map(|part| {
            FootprintItem {
                keep_data: part.goes_with(UninstallChoice::KeepData),
                everything: part.goes_with(UninstallChoice::Everything),
                ..FootprintItem::new(part.kind, part.path.clone(), part.sizes, part.kept)
            }
        });
    let items: Vec<FootprintItem> =
        std::iter::once(bundle).chain(copies).chain(parts).filter(|item| high.offers(item.kind.danger())).collect();
    let choices = if other_copy {
        let (sizes, count, parts) = going(&items, UninstallChoice::KeepData);
        vec![ChoiceView::this_copy(sizes, count, parts)]
    } else {
        UninstallChoice::ALL
            .into_iter()
            .filter(|&choice| high.offers(uninstall_category(choice).danger()))
            .map(|choice| {
                let (sizes, count, parts) = going(&items, choice);
                ChoiceView::new(choice, sizes, count, parts)
            })
            .collect()
    };
    AppDetail {
        summary,
        items,
        choices,
        categories,
        command: listed.installed_by.as_ref().map(fresher_core::InstalledBy::command),
        notice,
    }
}

/// What goes of `items` with `choice`: their sizes, how many they are, and their sizes by kind, largest first.
fn going(items: &[FootprintItem], choice: UninstallChoice) -> (Sizes, u32, Vec<PartSizes>) {
    let gone = items.iter().filter(|item| goes(item, choice));
    let (sizes, count) = gone
        .clone()
        .fold((Sizes::ZERO, 0_u32), |(sizes, count), item| (add(sizes, item.sizes), count.saturating_add(1)));
    let mut parts = by_kind(gone.map(|item| (item.kind, item.sizes)));
    parts.sort_by_key(|part| std::cmp::Reverse(part.sizes.allocated));
    (sizes, count, parts)
}

const fn goes(item: &FootprintItem, choice: UninstallChoice) -> bool {
    match choice {
        UninstallChoice::KeepData => item.keep_data,
        UninstallChoice::Everything => item.everything,
    }
}

#[cfg(test)]
#[path = "page_tests.rs"]
mod tests;
