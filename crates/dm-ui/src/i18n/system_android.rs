//! The stand-in for the system's preferred language on Android.

use super::Locale;

/// Android has no reliable way to ask from here; its host passes the activity's language to
/// [`DrumApp::with_system_locale`](crate::DrumApp::with_system_locale) instead.
pub(crate) fn system_language() -> Option<Locale> {
    None
}
