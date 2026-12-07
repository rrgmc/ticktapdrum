//! TickTapDrum on Windows, macOS and Linux.

// On Windows the app is a windowed program in every build, so starting it opens no console
// window. The log then has nowhere to go when the app is started from Explorer.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::path::PathBuf;

// What differs between the platforms, one file each, so a change to one platform's code touches
// only that platform's file. `linux.rs` is the fallback for every system that is neither Windows
// nor macOS.
#[cfg(windows)]
#[path = "platform/windows.rs"]
mod platform;
#[cfg(target_os = "macos")]
#[path = "platform/macos.rs"]
mod platform;
#[cfg(not(any(windows, target_os = "macos")))]
#[path = "platform/linux.rs"]
mod platform;

/// Where the app keeps its bank and other data. `DM_DATA_DIR` overrides it, so a development run
/// never touches a real install's data. Otherwise it is the platform's usual place for app data:
/// `%LOCALAPPDATA%` on Windows, `~/Library/Application Support` on macOS, and the XDG data folder
/// (`~/.local/share` by default) on Linux.
fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("DM_DATA_DIR") {
        return PathBuf::from(dir);
    }
    platform::platform_data_base()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("ticktapdrum")
}

struct Host {
    app: dm_ui::DrumApp,
}

impl eframe::App for Host {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        self.app.ui(ui);
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            // Shown only until the first frame, when DrumApp sets the title in its language.
            .with_title("TickTapDrum")
            // Room for the strip, the bar line and about 14 rows. eframe shrinks it to fit a
            // smaller screen.
            .with_inner_size([1280.0, 820.0])
            // Matches the Linux desktop file's name, so the dock shows the window under its icon.
            .with_app_id("ticktapdrum")
            // Groove files and packs can be dropped on the window to add them.
            .with_drag_and_drop(true)
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon-256.png"))
                    .unwrap_or_default(),
            ),
        ..Default::default()
    };
    let mut app = dm_ui::DrumApp::new(data_dir()).with_update_check();
    // Development shortcuts. `DM_SF2` plays any SoundFont without installing the bank;
    // `DM_BANK_ZIP` installs the bank from a local copy of its archive instead of downloading it.
    if let Some(path) = std::env::var_os("DM_BANK_ZIP") {
        app = app.with_local_archive(PathBuf::from(path));
    }
    if let Some(path) = std::env::var_os("DM_SF2") {
        app = app.with_soundfont_file(PathBuf::from(path));
    }
    eframe::run_native(
        "TickTapDrum",
        options,
        Box::new(move |cc| {
            platform::dark_title_bar(cc);
            Ok(Box::new(Host { app }))
        }),
    )
}
