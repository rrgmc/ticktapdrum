//! The sender on Android: a stub. `midir` has no Android backend, so there is no MIDI here. It
//! offers no outputs and no inputs, its status stays [`MidiStatus::Off`], and it ignores what it
//! is asked to do. Same interface as `sender.rs`, so `MidiOut` needs no platform cases.

use dm_audio::{LiveHits, MidiEvents};

use crate::{InputChoice, InputKit, KeyboardTarget, MidiStatus, SendHook, TransferStatus};

/// The interface's handle on the sender, which here does nothing.
pub(crate) struct Handle;

impl Handle {
    /// There is no MIDI here: the queue is dropped, and the engine's pushes into it fail
    /// harmlessly.
    pub(crate) fn start(events: MidiEvents, hook: Option<SendHook>) -> Self {
        let _ = (events, hook);
        Handle
    }

    pub(crate) fn select(&mut self, name: Option<String>) {
        let _ = name;
    }

    pub(crate) fn status(&self) -> MidiStatus {
        MidiStatus::Off
    }

    pub(crate) fn listen(&mut self, hits: LiveHits) {
        let _ = hits;
    }

    pub(crate) fn set_listening(&mut self, on: bool) {
        let _ = on;
    }

    pub(crate) fn select_input(&mut self, choice: InputChoice) {
        let _ = choice;
    }

    pub(crate) fn input_status(&self) -> MidiStatus {
        MidiStatus::Off
    }

    pub(crate) fn input_kit(&self) -> Option<InputKit> {
        None
    }

    pub(crate) fn send_style(&mut self, target: KeyboardTarget, name: String, data: Vec<u8>) {
        let _ = (target, name, data);
    }

    pub(crate) fn transfer(&self) -> TransferStatus {
        TransferStatus::Idle
    }
}

/// No outputs here.
pub(crate) fn outputs() -> Vec<String> {
    Vec::new()
}

/// No inputs here.
pub(crate) fn inputs() -> Vec<String> {
    Vec::new()
}
