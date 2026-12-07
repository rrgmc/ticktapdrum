//! No virtual output port: the platforms other than macOS and Linux (Windows among them) do not
//! let a program create one.

use midir::MidiOutputConnection;

use crate::MidiStatus;

/// The virtual port, where the platform can create one.
pub(super) const VIRTUAL: Option<&str> = None;

/// No virtual port here; [`VIRTUAL`] is `None`, so this is never called.
pub(super) fn open_virtual() -> Result<MidiOutputConnection, MidiStatus> {
    Err(MidiStatus::Missing)
}
