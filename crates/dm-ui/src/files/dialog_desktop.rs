//! The system's open and save dialogs, on a desktop.

use std::path::PathBuf;

use super::extension;
use crate::picker::PickKind;

/// Shows the system's dialog for a pick of `kind`, and returns the chosen path. `name` is the
/// project's name, which the save dialog suggests.
pub(crate) fn dialog(kind: PickKind, name: &str) -> Option<PathBuf> {
    let filter = match kind {
        PickKind::OpenProject | PickKind::SaveProject => tr!("projects-file-kind-project"),
        PickKind::ExportMidi => tr!("projects-file-kind-midi"),
        PickKind::ExportWav => tr!("projects-file-kind-wav"),
        PickKind::ExportStyle => tr!("projects-file-kind-style"),
        PickKind::OpenGrooves => tr!("grooves-file-kind"),
        PickKind::OpenSoundfont => tr!("soundbank-file-kind"),
    };
    let extension = extension(kind);
    let extensions: &[&str] = if kind == PickKind::OpenGrooves {
        // MIDI files, zips of them, and Yamaha keyboard styles, whose drums become grooves.
        &[
            "mid", "midi", "zip", "sty", "prs", "sst", "scp", "fps", "bcs",
        ]
    } else {
        &[extension]
    };
    let dialog = rfd::FileDialog::new().add_filter(filter, extensions);
    if kind.creates() {
        dialog
            .set_file_name(format!("{name}.{extension}"))
            .save_file()
    } else {
        dialog.pick_file()
    }
}
