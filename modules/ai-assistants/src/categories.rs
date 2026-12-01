//! The module's categories and their danger levels: code, since a category id is a `&'static str`.

use fresher_core::DangerLevel;

/// Every category, in the order the module lists them.
pub(crate) const CATEGORIES: [(&str, DangerLevel); 1] = [("ai-assistants.sessions", DangerLevel::High)];
