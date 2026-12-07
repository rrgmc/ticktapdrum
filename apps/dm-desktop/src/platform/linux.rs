//! What the app does differently on Linux, and on any other system that is neither Windows nor
//! macOS: this file is the fallback for all of them.

use std::path::PathBuf;

/// The folder that holds the app's data folder: the XDG data folder, `~/.local/share` by default.
pub(crate) fn platform_data_base() -> Option<PathBuf> {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
}

/// Nothing to do: only Windows needs the title bar made dark before the window shows.
pub(crate) fn dark_title_bar(_cc: &eframe::CreationContext<'_>) {}
