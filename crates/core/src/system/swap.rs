//! The swap in use.

use crate::{ByteSize, SystemError};

/// How much of the swap the system uses now. Read without root, from the system's own counter, and never written.
pub trait SwapUsage: Send + Sync {
    /// The bytes of swap in use; an error when the system does not say.
    fn used(&self) -> Result<ByteSize, SystemError>;
}
