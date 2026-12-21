//! Tap tempo: the tempo from taps on a button, in time with a song.
//!
//! As in Hydrogen: the second tap sets the tempo from the gap between the two, each later tap
//! uses the average of the last [`GAPS`] gaps, and a pause longer than [`RESET_AFTER`] starts a
//! new run. Each run has a number, so the app can undo a whole run as one step.

use std::collections::VecDeque;

use dm_audio::{MAX_BPM, MIN_BPM};

/// How many of the latest gaps between taps the tempo averages.
pub(crate) const GAPS: usize = 8;
/// A pause longer than this, in seconds, starts over. Longer than the gap at [`MIN_BPM`]
/// (1.5 s at 40 BPM), so the slowest tempo can still be tapped, with room for a late tap.
pub(crate) const RESET_AFTER: f64 = 2.0;
/// A tap closer than this to the one before, in seconds, is a bounce or a double tap and is
/// ignored. Well under the gap at [`MAX_BPM`] (0.25 s at 240 BPM).
pub(crate) const BOUNCE: f64 = 0.08;

#[derive(Clone, Default, Debug)]
pub(crate) struct TapTempo {
    /// The times of the taps of the current run, in seconds, oldest first. At most `GAPS + 1`.
    taps: VecDeque<f64>,
    /// The number of the current run.
    run: u64,
}

impl TapTempo {
    /// Takes a tap at `now`, in seconds. Returns the new tempo, a whole number of beats per
    /// minute within the app's range, from the second tap of a run on.
    pub(crate) fn tap(&mut self, now: f64) -> Option<f32> {
        match self.taps.back() {
            Some(&last) if now - last < BOUNCE => return None,
            Some(&last) if now - last <= RESET_AFTER => {}
            _ => {
                self.taps.clear();
                self.run += 1;
            }
        }
        self.taps.push_back(now);
        if self.taps.len() > GAPS + 1 {
            self.taps.pop_front();
        }
        let (first, last) = (*self.taps.front()?, *self.taps.back()?);
        let gaps = self.taps.len() - 1;
        if gaps == 0 {
            return None;
        }
        let gap = (last - first) / gaps as f64;
        Some(((60.0 / gap) as f32).round().clamp(MIN_BPM, MAX_BPM))
    }

    /// The number of the current run of taps, which changes whenever a run starts over.
    pub(crate) fn run(&self) -> u64 {
        self.run
    }

    /// Whether one tap has been taken at `now` and the next would set the tempo.
    pub(crate) fn waiting(&self, now: f64) -> bool {
        self.taps.len() == 1
            && self
                .taps
                .back()
                .is_some_and(|&last| now - last <= RESET_AFTER)
    }

    /// How long ago the last tap was, in seconds, if there was one.
    pub(crate) fn since_last(&self, now: f64) -> Option<f64> {
        self.taps.back().map(|&last| now - last)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn taps(tap: &mut TapTempo, times: &[f64]) -> Vec<Option<f32>> {
        times.iter().map(|&t| tap.tap(t)).collect()
    }

    #[test]
    fn the_second_tap_sets_the_tempo_from_the_gap() {
        let mut tap = TapTempo::default();
        assert_eq!(tap.tap(10.0), None);
        assert!(tap.waiting(10.5));
        assert_eq!(tap.tap(10.5), Some(120.0));
        assert!(!tap.waiting(10.6));
    }

    #[test]
    fn later_taps_average_the_last_eight_gaps() {
        let mut tap = TapTempo::default();
        // Eight gaps of 0.5 s (120 BPM), then one of 0.4 s: the average of the last eight is
        // (7 × 0.5 + 0.4) / 8 = 0.4875 s, 123 BPM. The first gap has dropped out.
        let mut times: Vec<f64> = (0..9).map(|i| f64::from(i) * 0.5).collect();
        times.push(4.4);
        let got = taps(&mut tap, &times);
        assert_eq!(got[8], Some(120.0));
        assert_eq!(got[9], Some(123.0));
        // Three gaps: 0.5, 0.5 and 0.8 s average to 0.6 s, 100 BPM.
        let mut tap = TapTempo::default();
        assert_eq!(
            *taps(&mut tap, &[0.0, 0.5, 1.0, 1.8]).last().unwrap(),
            Some(100.0)
        );
    }

    #[test]
    fn a_long_pause_starts_a_new_run() {
        let mut tap = TapTempo::default();
        taps(&mut tap, &[0.0, 0.5, 1.0]);
        let run = tap.run();
        // After the pause, the gap of 3 s does not count: this tap starts over.
        assert_eq!(tap.tap(1.0 + RESET_AFTER + 1.0), None);
        assert_ne!(tap.run(), run);
        assert_eq!(tap.tap(4.0 + 0.6), Some(100.0));
    }

    #[test]
    fn taps_within_a_run_share_its_number() {
        let mut tap = TapTempo::default();
        tap.tap(0.0);
        let run = tap.run();
        taps(&mut tap, &[0.5, 1.0, 1.5]);
        assert_eq!(tap.run(), run);
    }

    #[test]
    fn the_tempo_stays_in_range() {
        let mut tap = TapTempo::default();
        // 0.1 s apart would be 600 BPM.
        assert_eq!(*taps(&mut tap, &[0.0, 0.1]).last().unwrap(), Some(MAX_BPM));
        // 1.9 s apart would be about 32 BPM.
        let mut tap = TapTempo::default();
        assert_eq!(*taps(&mut tap, &[0.0, 1.9]).last().unwrap(), Some(MIN_BPM));
    }

    #[test]
    fn a_bounce_is_ignored() {
        let mut tap = TapTempo::default();
        tap.tap(0.0);
        assert_eq!(tap.tap(0.02), None);
        assert_eq!(tap.tap(0.5), Some(120.0));
    }
}
