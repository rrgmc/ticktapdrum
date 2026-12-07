//! What the app does differently on macOS.

use std::path::PathBuf;

/// The folder that holds the app's data folder: `~/Library/Application Support`.
pub(crate) fn platform_data_base() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support"))
}

/// Nothing to do: only Windows needs the title bar made dark before the window shows.
pub(crate) fn dark_title_bar(_cc: &eframe::CreationContext<'_>) {}
