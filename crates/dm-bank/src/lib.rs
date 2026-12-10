//! Downloads, verifies and installs the instrument bank, and keeps the SoundFonts a person adds.
//!
//! The bank is never bundled. See "How the bank is downloaded" in `docs/DESIGN.md`.
//!
//! The pinned archive download, verification, extraction, and marker logic lives in `sm-bank`;
//! this crate re-exports it and adds TickTapDrum's user-added SoundFonts in `soundfonts/`
//! (see [`add_soundfont`] and `src/soundfonts.rs`).

mod soundfonts;

pub use sm_bank::{
    ArchiveBank as BankInfo, BankError, COLOMBO_ARCHIVE as COLOMBO, Progress, install_from_archive,
    installed,
};
pub use soundfonts::{
    SOUNDFONTS_DIR, UserSoundfont, add_soundfont, find_soundfont, remove_soundfont,
    soundfont_file_name, soundfonts, soundfonts_dir,
};

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

/// Sent with every request. Generic on purpose: it names the program, nothing about the user.
const USER_AGENT: &str = concat!("ticktapdrum/", env!("CARGO_PKG_VERSION"));

/// Downloads the archive into `dir`, verifies it, extracts and verifies the member, and returns
/// the `.sf2` path. Blocking: run it on a worker thread. Removes partial and mismatched files.
///
/// Returns at once if the bank is already installed. Reuses a verified archive left in `dir` by
/// an install that stopped during extraction, after checking its digest again.
pub fn install(
    dir: &Path,
    bank: &BankInfo,
    progress: &dyn Fn(Progress),
    cancel: &AtomicBool,
) -> Result<PathBuf, BankError> {
    sm_bank::install(dir, bank, Some(USER_AGENT), progress, cancel)
}

#[cfg(test)]
mod tests;
