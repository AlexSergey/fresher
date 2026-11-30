//! The product's website, opened in the browser on the user's click: how the user checks for a newer version, since
//! the app itself makes no network request.

use fresher_core::CommandError;

use crate::Engine;
use crate::error::EngineError;

impl Engine {
    /// Opens the product's website at its download section in the default browser. The address is the system
    /// adapter's own; the UI names none. A system that cannot open it is an internal error.
    pub fn open_website(&self) -> Result<(), CommandError> {
        self.shared.ports.system_ui.open_website().map_err(|error| EngineError::SystemUi(error).into())
    }
}

#[cfg(test)]
mod tests {
    mod negative {
        use std::sync::Arc;

        use fresher_core::{CommandError, SystemUiError};
        use fresher_testing::{FakeSystemUi, SystemUiCall};

        use crate::testing::{Fixture, ScriptedWalk};

        #[test]
        fn a_system_that_cannot_open_the_website_is_an_internal_error() {
            let failing = FakeSystemUi::failing(SystemUiError::Failed { reason: "no browser".into() });
            let fixture = Fixture::new(ScriptedWalk::new()).system_ui(failing);
            let system_ui = Arc::clone(&fixture.system_ui);

            assert_eq!(fixture.engine().open_website(), Err(CommandError::Internal));
            assert_eq!(system_ui.calls(), [SystemUiCall::OpenWebsite]);
        }
    }

    mod positive {
        use std::sync::Arc;

        use fresher_testing::SystemUiCall;

        use crate::testing::{Fixture, ScriptedWalk};

        #[test]
        fn open_website_reaches_the_system_ui_port_once() {
            let fixture = Fixture::new(ScriptedWalk::new());
            let system_ui = Arc::clone(&fixture.system_ui);

            assert_eq!(fixture.engine().open_website(), Ok(()));
            assert_eq!(system_ui.calls(), [SystemUiCall::OpenWebsite]);
        }
    }
}
