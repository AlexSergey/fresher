//! The other accounts of this Mac, by name.

use crate::SystemError;

/// The Mac's other local accounts. Read without root and without a prompt, never from their files; the names stay
/// in memory and are never written anywhere.
pub trait Accounts: Send + Sync {
    /// The short names of the other accounts that have a home folder, sorted, one per account; the current user's is
    /// never among them.
    fn others(&self) -> Result<Vec<String>, SystemError>;
}
