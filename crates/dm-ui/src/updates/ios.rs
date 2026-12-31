//! The stand-in for the update check on iOS, which has none: the App Store updates the app. It also
//! keeps the check's TLS library out of the app; see `crates/dm-groove/Cargo.toml`.

use crate::store::Store;

/// Never exists, so none of these can be called.
pub(crate) enum Updates {}

impl Updates {
    pub(crate) fn check_now(&mut self, _ctx: &egui::Context, _store: &Store) {
        match *self {}
    }

    pub(crate) fn poll(
        &mut self,
        _ctx: &egui::Context,
        _store: &Store,
        _now: f64,
    ) -> Option<String> {
        match *self {}
    }

    pub(crate) fn checking(&self) -> bool {
        match *self {}
    }

    pub(crate) fn ui(&mut self, _ctx: &egui::Context, _store: &Store) {
        match *self {}
    }
}
