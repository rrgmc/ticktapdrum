//! Which app installed this copy, and so whether it may look for a newer version by itself.
//!
//! Google Play updates the copies it installs, and its rules do not let such a copy update in
//! another way. The update check offers a download from GitHub, so a copy from Play goes without
//! it. Every other copy, such as an APK from GitHub, keeps it.

/// The package name of the Google Play app.
const GOOGLE_PLAY: &str = "com.android.vending";

/// Whether a copy that `installer` installed checks for a newer version. `installer` is a package
/// name, or `None` when Android names none, as for an app installed with `adb`.
pub fn checks_for_updates(installer: Option<&str>) -> bool {
    installer != Some(GOOGLE_PLAY)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copy_from_google_play_does_not_check() {
        assert!(!checks_for_updates(Some("com.android.vending")));
    }

    #[test]
    fn every_other_copy_checks() {
        assert!(checks_for_updates(None));
        // The system's own installer, for an APK opened in a browser or a file manager.
        assert!(checks_for_updates(Some(
            "com.google.android.packageinstaller"
        )));
        assert!(checks_for_updates(Some("org.example.installer")));
        assert!(checks_for_updates(Some("com.android.vending.other")));
    }
}
