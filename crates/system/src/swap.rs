//! `MacSwap`: the swap in use, from the system's counter.

use fresher_core::{ByteSize, SwapUsage, SystemError};

/// The swap in use as the system counts it; no process is spawned and no root is needed.
#[derive(Clone, Copy, Debug, Default)]
pub struct MacSwap;

impl SwapUsage for MacSwap {
    fn used(&self) -> Result<ByteSize, SystemError> {
        fresher_macos::swap_used().map(ByteSize::new).map_err(|error| SystemError { reason: error.to_string() })
    }
}

#[cfg(test)]
mod tests {
    mod positive {
        use fresher_core::SwapUsage;

        use crate::swap::MacSwap;

        #[test]
        fn mac_swap_answers_a_size() {
            assert!(MacSwap.used().is_ok());
        }
    }
}
