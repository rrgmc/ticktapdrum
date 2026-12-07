//! The stand-in for the system's dialogs on a phone.

use std::path::PathBuf;

use crate::picker::PickKind;

/// Phones have no system dialog: Android uses the host's picker, iOS the export folder.
pub(crate) fn dialog(_kind: PickKind, _name: &str) -> Option<PathBuf> {
    None
}
