//! Telling people when a newer TickTapDrum is out. A check on a worker thread reads the
//! `update.json` each release attaches (the `update-check` crate of personal-ai-shared); a
//! dialog offers the download for this system, skipping that version, or later. Nothing is
//! downloaded or installed by the app. A host turns it on with
//! [`crate::DrumApp::with_update_check`].
//!
//! The first automatic check runs a few seconds after start, then every few hours while the app
//! runs; the crate allows one fetch a day. The ☰ menu's Settings turn automatic checks off and
//! check at once.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

use update_check::{CheckResult, Options, Outcome, State, Trigger, Update};

use crate::store::Store;
use crate::widgets;

/// Where the releases are.
const OWNER: &str = "rrgmc";
const REPO: &str = "ticktapdrum";
/// Overrides the manifest's address, for trying a release before it exists: a `file://` URL or
/// a local server.
const URL_VARIABLE: &str = "TICKTAPDRUM_UPDATE_URL";
/// Seconds after start before the first automatic check, so it never slows the start.
const FIRST_DELAY: f64 = 5.0;
/// Seconds between automatic checks while the app runs; the crate fetches at most once a day.
const RECHECK: f64 = 6.0 * 60.0 * 60.0;

/// Runs one check. The app's is [`update_check::check`]; tests pass a stand-in.
type Runner = Arc<dyn Fn(&Options, &State, Trigger) -> CheckResult + Send + Sync>;

pub(crate) struct Updates {
    options: Options,
    run: Runner,
    /// The check running on its worker thread, and why it runs.
    job: Option<(Trigger, Receiver<CheckResult>)>,
    /// The update the dialog shows, until the person answers.
    shown: Option<Update>,
    /// When the next automatic check is due, on egui's clock in seconds.
    next_auto: f64,
}

/// What the person chose in the dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Answer {
    /// Open this address in the browser: the download, or the release page.
    Open(String),
    Skip,
    Later,
}

impl Updates {
    pub(crate) fn new() -> Self {
        let url = std::env::var(URL_VARIABLE)
            .ok()
            .filter(|u| !u.is_empty())
            .unwrap_or_else(|| update_check::manifest_url(OWNER, REPO));
        Self::with_runner(
            Options::new("ticktapdrum", env!("CARGO_PKG_VERSION"), url),
            Arc::new(update_check::check),
        )
    }

    fn with_runner(options: Options, run: Runner) -> Self {
        Self {
            options,
            run,
            job: None,
            shown: None,
            next_auto: FIRST_DELAY,
        }
    }

    /// Starts a check now, unless one is running. A manual check ignores the throttle, the
    /// setting and a skipped version.
    pub(crate) fn check_now(&mut self, ctx: &egui::Context, store: &Store) {
        self.start(ctx, store, Trigger::Manual);
    }

    fn start(&mut self, ctx: &egui::Context, store: &Store, trigger: Trigger) {
        if self.job.is_some() {
            return;
        }
        let (tx, rx) = channel();
        let (options, run, state, ctx) = (
            self.options.clone(),
            Arc::clone(&self.run),
            store.update_state(),
            ctx.clone(),
        );
        std::thread::spawn(move || {
            let _ = tx.send(run(&options, &state, trigger));
            ctx.request_repaint();
        });
        self.job = Some((trigger, rx));
    }

    /// Call each frame with egui's clock. Starts the automatic check when it is due, and takes a
    /// finished check's result: the state is kept, an update opens the dialog. Returns a line
    /// for the notice after a manual check that found nothing.
    pub(crate) fn poll(&mut self, ctx: &egui::Context, store: &Store, now: f64) -> Option<String> {
        if self.job.is_none() && now >= self.next_auto {
            self.next_auto = now + RECHECK;
            self.start(ctx, store, Trigger::Automatic);
        }
        if self.job.is_none() {
            ctx.request_repaint_after(Duration::from_secs_f64((self.next_auto - now).max(0.0)));
        }
        let (trigger, rx) = self.job.as_ref()?;
        let result = match rx.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => {
                self.job = None;
                return None;
            }
        };
        let trigger = *trigger;
        self.job = None;
        if result.state != store.update_state()
            && let Err(e) = store.set_update_state(&result.state)
        {
            tracing::warn!("could not keep the update check's state: {e}");
        }
        match result.outcome {
            Outcome::UpdateAvailable(update) => {
                self.shown = Some(update);
                None
            }
            Outcome::UpToDate if trigger == Trigger::Manual => Some(tr!(
                "updates-latest",
                version = self.options.current_version.as_str()
            )),
            Outcome::Failed(_) if trigger == Trigger::Manual => Some(tr!("updates-failed")),
            _ => None,
        }
    }

    /// Whether a check started from the menu is still running.
    pub(crate) fn checking(&self) -> bool {
        matches!(self.job, Some((Trigger::Manual, _)))
    }

    /// Shows the dialog while there is an update to tell of, and acts on the answer. Call it each
    /// frame.
    pub(crate) fn ui(&mut self, ctx: &egui::Context, store: &Store) {
        let Some(update) = &self.shown else {
            return;
        };
        let current = self.options.current_version.as_str();
        let title = tr!("updates-title", version = update.version.as_str());
        let mut answer = None;
        let dialog = widgets::dialog(ctx, "updates", &title, |ui| {
            ui.label(
                egui::RichText::new(tr!("updates-body", current = current))
                    .size(widgets::TEXT_SIZE),
            );
            if !update.notes.trim().is_empty() {
                ui.separator();
                for (heading, line) in plain_notes(&update.notes) {
                    let text = egui::RichText::new(line);
                    ui.label(if heading { text.strong() } else { text });
                }
                ui.separator();
            }
            ui.horizontal_wrapped(|ui| {
                let (word, url) = match &update.asset {
                    Some(asset) => (tr!("updates-download"), asset.url.clone()),
                    None => (tr!("updates-open-page"), update.url.clone()),
                };
                if ui
                    .add(widgets::button(crate::icons::ARROW_DOWN, &word))
                    .on_hover_text(url.as_str())
                    .clicked()
                {
                    answer = Some(Answer::Open(url));
                }
                if ui.add(widgets::button("", &tr!("updates-skip"))).clicked() {
                    answer = Some(Answer::Skip);
                }
                if ui.add(widgets::button("", &tr!("updates-later"))).clicked() {
                    answer = Some(Answer::Later);
                }
            });
        });
        if answer.is_none() && dialog.closed {
            answer = Some(Answer::Later);
        }
        if let Some(answer) = answer {
            if let Answer::Open(url) = &answer {
                ctx.open_url(egui::OpenUrl::new_tab(url));
            }
            self.answer(store, &answer);
        }
    }

    /// Closes the dialog; "Skip" keeps the version so automatic checks stay quiet about it.
    fn answer(&mut self, store: &Store, answer: &Answer) {
        let Some(update) = self.shown.take() else {
            return;
        };
        if *answer == Answer::Skip {
            let state = State {
                skipped_version: Some(update.version),
                ..store.update_state()
            };
            if let Err(e) = store.set_update_state(&state) {
                tracing::warn!("could not keep the skipped version: {e}");
            }
        }
    }
}

/// The release notes, which are Markdown, as lines to show: headings without their `#`
/// (marked `true`), list items with a bullet, and no blank lines.
fn plain_notes(notes: &str) -> Vec<(bool, String)> {
    notes
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| {
            if let Some(heading) = l.strip_prefix('#') {
                (true, heading.trim_start_matches('#').trim().to_owned())
            } else if let Some(item) = l.strip_prefix("- ").or_else(|| l.strip_prefix("* ")) {
                (false, format!("• {item}"))
            } else {
                (false, l.to_owned())
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::time::{Instant, SystemTime};

    use super::*;

    fn store(name: &str) -> (Store, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("dm-updates-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        (Store::new(&dir), dir)
    }

    fn update(version: &str) -> Update {
        Update {
            version: version.to_owned(),
            notes: String::new(),
            published: None,
            url: "https://e.com/r".to_owned(),
            asset: None,
        }
    }

    /// A runner that answers `outcome`, sets `last_check`, and records the triggers it saw.
    fn runner(outcome: Outcome, seen: Arc<Mutex<Vec<Trigger>>>) -> Runner {
        Arc::new(move |_, state, trigger| {
            seen.lock().unwrap().push(trigger);
            CheckResult {
                outcome: outcome.clone(),
                state: State {
                    last_check: Some(SystemTime::UNIX_EPOCH + Duration::from_secs(1000)),
                    ..state.clone()
                },
            }
        })
    }

    /// Polls until the job is done, and returns the last poll's answer.
    fn settle(u: &mut Updates, ctx: &egui::Context, store: &Store, now: f64) -> Option<String> {
        let start = Instant::now();
        loop {
            let line = u.poll(ctx, store, now);
            if u.job.is_none() || start.elapsed() > Duration::from_secs(5) {
                return line;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn the_first_automatic_check_waits_then_shows_the_update() {
        let (store, dir) = store("auto");
        let ctx = egui::Context::default();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let mut u = Updates::with_runner(
            Options::new("t", "1.0.0", "file:///none"),
            runner(Outcome::UpdateAvailable(update("1.1.0")), Arc::clone(&seen)),
        );
        assert_eq!(u.poll(&ctx, &store, 1.0), None);
        assert!(u.job.is_none(), "nothing runs before the delay");
        assert_eq!(settle(&mut u, &ctx, &store, FIRST_DELAY), None);
        assert_eq!(*seen.lock().unwrap(), vec![Trigger::Automatic]);
        assert_eq!(u.shown.as_ref().map(|s| s.version.as_str()), Some("1.1.0"));
        assert!(
            store.update_state().last_check.is_some(),
            "the state is kept"
        );
        // The next automatic check waits for RECHECK.
        assert_eq!(u.poll(&ctx, &store, FIRST_DELAY + 1.0), None);
        assert!(u.job.is_none());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn notes_lose_their_markdown_marks() {
        assert_eq!(
            plain_notes(
                "### Added

- One.
* Two.
Plain."
            ),
            vec![
                (true, "Added".to_owned()),
                (false, "• One.".to_owned()),
                (false, "• Two.".to_owned()),
                (false, "Plain.".to_owned()),
            ]
        );
    }

    #[test]
    fn skip_keeps_the_version_and_later_does_not() {
        let (store, dir) = store("skip");
        let ctx = egui::Context::default();
        let mut u = Updates::with_runner(
            Options::new("t", "1.0.0", "file:///none"),
            runner(Outcome::UpToDate, Arc::default()),
        );
        u.shown = Some(update("1.1.0"));
        u.answer(&store, &Answer::Later);
        assert!(u.shown.is_none());
        assert_eq!(store.update_state().skipped_version, None);
        u.shown = Some(update("1.1.0"));
        u.answer(&store, &Answer::Skip);
        assert_eq!(
            store.update_state().skipped_version.as_deref(),
            Some("1.1.0")
        );
        drop(ctx);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_manual_check_tells_when_nothing_is_newer_or_it_failed() {
        let (store, dir) = store("manual");
        let ctx = egui::Context::default();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let mut u = Updates::with_runner(
            Options::new("t", "1.0.0", "file:///none"),
            runner(Outcome::UpToDate, Arc::clone(&seen)),
        );
        u.check_now(&ctx, &store);
        assert!(u.checking());
        // Other tests switch the language, so only what every language's line holds is checked.
        let line = settle(&mut u, &ctx, &store, 0.0).expect("a line for the notice");
        assert!(line.contains("1.0.0"), "{line}");
        assert_eq!(*seen.lock().unwrap(), vec![Trigger::Manual]);

        let mut u = Updates::with_runner(
            Options::new("t", "1.0.0", "file:///none"),
            runner(
                Outcome::Failed(update_check::Error::Fetch("offline".into())),
                Arc::default(),
            ),
        );
        u.check_now(&ctx, &store);
        assert!(settle(&mut u, &ctx, &store, 0.0).is_some());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_automatic_check_that_finds_nothing_says_nothing() {
        let (store, dir) = store("quiet");
        let ctx = egui::Context::default();
        let mut u = Updates::with_runner(
            Options::new("t", "1.0.0", "file:///none"),
            runner(
                Outcome::Failed(update_check::Error::Fetch("offline".into())),
                Arc::default(),
            ),
        );
        assert_eq!(settle(&mut u, &ctx, &store, FIRST_DELAY), None);
        assert!(u.shown.is_none());
        let _ = std::fs::remove_dir_all(dir);
    }
}
