//! The first-run screen: whether it is due.

use serde::Serialize;
use ts_rs::TS;

use crate::Access;

/// The answer of `get_onboarding`: whether the first-run screen shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OnboardingView {
    /// The screen was never answered and Full Disk Access is denied or could not be told.
    pub due: bool,
}

impl OnboardingView {
    /// The view of the answer and of Full Disk Access as the engine last knew it. A system without the permission is
    /// never asked for it.
    pub fn of(answered: bool, all_files: Access) -> Self {
        Self { due: !answered && matches!(all_files, Access::Denied | Access::Unknown) }
    }
}

#[cfg(test)]
mod tests {
    mod negative {
        use crate::{Access, OnboardingView};

        #[test]
        fn a_granted_mac_is_not_due() {
            assert!(!OnboardingView::of(false, Access::Granted).due);
        }

        #[test]
        fn a_system_without_the_permission_is_not_due() {
            assert!(!OnboardingView::of(false, Access::NotApplicable).due);
        }

        #[test]
        fn an_answered_first_run_is_not_due() {
            for access in Access::ALL {
                assert!(!OnboardingView::of(true, access).due, "{access:?}");
            }
        }
    }

    mod positive {
        use serde_json::json;

        use crate::{Access, OnboardingView};

        #[test]
        fn a_denied_mac_without_an_answer_is_due() {
            let view = OnboardingView::of(false, Access::Denied);

            assert!(view.due);
            assert_eq!(serde_json::to_value(view).unwrap(), json!({ "due": true }));
        }

        #[test]
        fn an_unknown_access_without_an_answer_is_due() {
            assert!(OnboardingView::of(false, Access::Unknown).due);
        }
    }
}
