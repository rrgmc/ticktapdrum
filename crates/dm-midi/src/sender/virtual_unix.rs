//! The app's virtual output port, on macOS and Linux, where the system lets a program create one.

use midir::os::unix::VirtualOutput;
use midir::{MidiOutput, MidiOutputConnection};

use super::CLIENT_NAME;
use crate::MidiStatus;

/// The virtual port, where the platform can create one.
pub(super) const VIRTUAL: Option<&str> = Some(crate::VIRTUAL_PORT);

/// Creates the app's virtual output port.
pub(super) fn open_virtual() -> Result<MidiOutputConnection, MidiStatus> {
    let output = MidiOutput::new(CLIENT_NAME).map_err(|e| MidiStatus::Failed(e.to_string()))?;
    output
        .create_virtual(crate::VIRTUAL_PORT)
        .map_err(|e| MidiStatus::Failed(e.to_string()))
}
