//! The system's preferred language, from `sys-locale`, on every system but Android.

use super::{Locale, best_match};

/// The first of the system's preferred languages that the interface is translated into.
pub(crate) fn system_language() -> Option<Locale> {
    sys_locale::get_locales().find_map(|tag| best_match(&tag))
}
