//! The drum pads: one big pad per row, to play with a finger. See "Drum pads" in
//! `docs/DESIGN.md`.
//!
//! The pads show the project's rows in row order, with each row's picture and colour, in a grid
//! of pads as large and as square as the area allows. They take half the screen, beside or under
//! the step grid, or all of it: the Pads button in the strip moves through grid, half and full.
//!
//! A pad plays when the finger or mouse button goes down, never when it lifts. Every finger on
//! a touch screen counts: egui reports each one as a [`egui::Event::Touch`], and the first one
//! also as a mouse press, which is skipped so it does not play twice. On a desktop, number and
//! letter keys play the pads too, in the order 1 to 0, Q to P, A to L and Z to M.
//!
//! A hit goes to the engine as a live hit (`dm_audio::Engine::live_hit`), the path MIDI in's hits
//! take, so while the pattern plays it records as MIDI in records. With the step levels on, the
//! pad's height chooses the level: the bottom of a pad plays soft and, with loud steps too, the
//! top plays loud.

use std::time::{Duration, Instant};

use dm_project::{ACCENT_VELOCITY, DEFAULT_VELOCITY, Project, SOFT_VELOCITY, StepLevels};
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

use crate::pictures::RowLabels;

/// Whether this build runs on a desktop, which has a keyboard: the pads then show the key that
/// plays each one.
const DESKTOP: bool = !cfg!(any(target_os = "android", target_os = "ios"));

/// How long a touch takes to reach the app, in seconds, from the finger landing to the frame
/// that reads it. A pad hit's time is moved this much earlier, so a hit recorded while the
/// pattern plays lands where the player heard the beat. Only touches count; the mouse and the
/// keyboard are not corrected.
///
/// **To be measured on a real phone.** It is 0 until then: Android's touch-to-sound delay was not
/// measured before the pads were built, and the emulator cannot measure it. At 120 BPM a step
/// lasts 0.125 s, so a value of 0.0625 would move every touch half a step earlier.
pub(crate) const TOUCH_DELAY_SECONDS: f64 = 0.0;

/// The space between two pads.
const GAP: f32 = 8.0;
/// The share of the area the grid keeps in the half screen view.
const GRID_SHARE: f32 = 0.5;
/// The shortest a grid row may be in the half screen view with the grid above the pads, in
/// points. Shorter, and a screen wider than tall puts the grid beside the pads instead.
const MIN_STACKED_ROW: f32 = 24.0;
/// The grid's header and bar indicator, which the rows do not get.
const GRID_EXTRA: f32 = 36.0;
/// How long a pad stays lit after a hit, in seconds.
const FLASH_SECONDS: f64 = 0.3;
/// How faded a pad is whose row mute or solo silences.
const SILENT_FADE: f32 = 0.4;
/// The size of the key hint on a desktop.
const KEY_SIZE: f32 = 13.0;

/// What the screen shows under the strip. A device setting, not part of any project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum PadsView {
    /// The step grid alone.
    #[default]
    Grid,
    /// The step grid and the pads, each on half the screen.
    Half,
    /// The pads alone.
    Full,
}

impl PadsView {
    /// The next choice, for the strip's Pads button: grid, half, full, then the grid again.
    pub(crate) fn next(self) -> Self {
        match self {
            Self::Grid => Self::Half,
            Self::Half => Self::Full,
            Self::Full => Self::Grid,
        }
    }

    /// Whether the pads show.
    pub(crate) fn shows_pads(self) -> bool {
        self != Self::Grid
    }

    /// Whether the step grid shows.
    pub(crate) fn shows_grid(self) -> bool {
        self != Self::Full
    }

    /// How the setting is written to the device.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Grid => "grid",
            Self::Half => "half",
            Self::Full => "full",
        }
    }

    pub(crate) fn from_str(text: &str) -> Self {
        match text.trim() {
            "half" => Self::Half,
            "full" => Self::Full,
            _ => Self::Grid,
        }
    }
}

/// The Pads button's hover text in `view`: what shows, and what a tap shows next.
pub(crate) fn button_tip(view: PadsView) -> String {
    match view {
        PadsView::Grid => tr!("pads-tip-grid"),
        PadsView::Half => tr!("pads-tip-half"),
        PadsView::Full => tr!("pads-tip-full"),
    }
}

/// Where the grid and the pads go in the area under the strip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Arrangement {
    /// The grid alone.
    Grid,
    /// The grid above, the pads below.
    Stacked,
    /// The grid on the left, the pads on the right.
    Side,
    /// The pads alone.
    Pads,
}

/// How to arrange `view` in an area of `size` points, for a project of `rows` rows. Half and half
/// puts the grid above the pads, so a hit shows on its step under the finger's column, unless
/// that leaves grid rows shorter than [`MIN_STACKED_ROW`] on a screen wider than tall, such as a
/// phone in landscape: there the grid goes on the left.
pub(crate) fn arrange(view: PadsView, size: Vec2, rows: usize) -> Arrangement {
    match view {
        PadsView::Grid => Arrangement::Grid,
        PadsView::Full => Arrangement::Pads,
        PadsView::Half => {
            let row = (size.y * GRID_SHARE - GRID_EXTRA) / rows.max(1) as f32;
            if row >= MIN_STACKED_ROW || size.x <= size.y {
                Arrangement::Stacked
            } else {
                Arrangement::Side
            }
        }
    }
}

/// The grid's part of `area` in `arrangement`, before its bar indicator: all of it, the top or
/// left half, or none.
pub(crate) fn grid_rect(arrangement: Arrangement, area: Rect) -> Option<Rect> {
    match arrangement {
        Arrangement::Grid => Some(area),
        Arrangement::Pads => None,
        Arrangement::Stacked => Some(Rect::from_min_max(
            area.min,
            Pos2::new(
                area.max.x,
                area.min.y + (area.height() * GRID_SHARE).floor(),
            ),
        )),
        Arrangement::Side => Some(Rect::from_min_max(
            area.min,
            Pos2::new(area.min.x + (area.width() * GRID_SHARE).floor(), area.max.y),
        )),
    }
}

/// The pads' part of `area` in `arrangement`: what the grid leaves, less a gap, or none.
pub(crate) fn pads_rect(arrangement: Arrangement, area: Rect) -> Option<Rect> {
    match (arrangement, grid_rect(arrangement, area)) {
        (Arrangement::Grid, _) => None,
        (Arrangement::Pads, _) => Some(area),
        (Arrangement::Stacked, Some(grid)) => Some(Rect::from_min_max(
            Pos2::new(area.min.x, grid.max.y + GAP),
            area.max,
        )),
        (Arrangement::Side, Some(grid)) => Some(Rect::from_min_max(
            Pos2::new(grid.max.x + GAP, area.min.y),
            area.max,
        )),
        _ => None,
    }
}

/// How many columns and rows of pads hold `count` pads in `size`, with [`GAP`] between them: the
/// choice whose pads have the longest short side; of two equal ones, the one with fewer empty
/// places, then the squarer. Returns `(columns, rows)`; `(0, 0)` for no pads.
pub(crate) fn pad_grid(count: usize, size: Vec2) -> (usize, usize) {
    let mut best = (0, 0);
    let mut best_score = (f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
    for columns in 1..=count {
        let rows = count.div_ceil(columns);
        let cell = cell_size(size, columns, rows);
        let short = cell.x.min(cell.y);
        let square = short / cell.x.max(cell.y).max(1.0);
        let empty = (columns * rows - count) as f32;
        let score = (short.floor(), -empty, square);
        if score > best_score {
            best = (columns, rows);
            best_score = score;
        }
    }
    best
}

fn cell_size(size: Vec2, columns: usize, rows: usize) -> Vec2 {
    Vec2::new(
        (size.x - GAP * (columns as f32 - 1.0)) / columns as f32,
        (size.y - GAP * (rows as f32 - 1.0)) / rows as f32,
    )
}

/// Where each of `count` pads goes in `area`, in row order: left to right, top to bottom, with a
/// last line that is not full centred.
pub(crate) fn pad_rects(count: usize, area: Rect) -> Vec<Rect> {
    let (columns, rows) = pad_grid(count, area.size());
    if columns == 0 {
        return Vec::new();
    }
    let cell = cell_size(area.size(), columns, rows);
    (0..count)
        .map(|i| {
            let (line, column) = (i / columns, i % columns);
            let in_line = (count - line * columns).min(columns);
            let indent = (columns - in_line) as f32 * (cell.x + GAP) / 2.0;
            let min = area.min
                + Vec2::new(
                    indent + column as f32 * (cell.x + GAP),
                    line as f32 * (cell.y + GAP),
                );
            Rect::from_min_size(min, cell)
        })
        .collect()
}

/// The keys that play the pads on a desktop, in pad order: the number row, then the three letter
/// rows of a QWERTY keyboard, each from the left. Enough for every row a project can have.
const KEYS: [(egui::Key, &str); 36] = {
    use egui::Key::*;
    [
        (Num1, "1"),
        (Num2, "2"),
        (Num3, "3"),
        (Num4, "4"),
        (Num5, "5"),
        (Num6, "6"),
        (Num7, "7"),
        (Num8, "8"),
        (Num9, "9"),
        (Num0, "0"),
        (Q, "Q"),
        (W, "W"),
        (E, "E"),
        (R, "R"),
        (T, "T"),
        (Y, "Y"),
        (U, "U"),
        (I, "I"),
        (O, "O"),
        (P, "P"),
        (A, "A"),
        (S, "S"),
        (D, "D"),
        (F, "F"),
        (G, "G"),
        (H, "H"),
        (J, "J"),
        (K, "K"),
        (L, "L"),
        (Z, "Z"),
        (X, "X"),
        (C, "C"),
        (V, "V"),
        (B, "B"),
        (N, "N"),
        (M, "M"),
    ]
};

/// The pad that `key` plays, if any.
pub(crate) fn pad_for_key(key: egui::Key) -> Option<usize> {
    KEYS.iter().position(|&(k, _)| k == key)
}

/// The name of the key that plays pad `pad`, if one does.
pub(crate) fn key_hint(pad: usize) -> Option<&'static str> {
    KEYS.get(pad).map(|&(_, name)| name)
}

/// The velocity a hit plays and records at, `from_top` of the way down its pad (0 at the top,
/// 1 at the bottom), with `levels` chosen by the step levels button. On and off has one level
/// everywhere, normal. Soft makes the bottom third soft. Loud and soft makes the top third loud
/// and the bottom third soft. The velocities are the step levels themselves, which recording
/// keeps as they are (see `record::level`).
pub(crate) fn zone_velocity(levels: StepLevels, from_top: f32) -> u8 {
    let third = (from_top.clamp(0.0, 1.0) * 3.0).floor() as u8;
    match (levels, third) {
        (StepLevels::OnOff, _) => DEFAULT_VELOCITY,
        (StepLevels::Soft, 0 | 1) => DEFAULT_VELOCITY,
        (StepLevels::LoudAndSoft, 0) => ACCENT_VELOCITY,
        (StepLevels::LoudAndSoft, 1) => DEFAULT_VELOCITY,
        _ => SOFT_VELOCITY,
    }
}

/// When a hit reported at `now` was made, for an input that arrives `delay` seconds late: see
/// [`TOUCH_DELAY_SECONDS`].
pub(crate) fn hit_time(now: Instant, delay: f64) -> Instant {
    if !delay.is_finite() || delay <= 0.0 {
        return now;
    }
    now.checked_sub(Duration::from_secs_f64(delay))
        .unwrap_or(now)
}

/// One hit on a pad this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PadHit {
    /// The row the pad belongs to.
    pub(crate) row: usize,
    /// The row's drum key.
    pub(crate) key: u8,
    /// The velocity, from the pad's level zones.
    pub(crate) velocity: u8,
    /// Whether a finger made it, rather than a mouse or a key: only touches arrive late enough
    /// to correct (see [`TOUCH_DELAY_SECONDS`]).
    pub(crate) touch: bool,
}

/// The pads' state across frames.
#[derive(Default)]
pub(crate) struct Pads {
    /// The keys played lately, by a pad, a key or MIDI in, each with when (egui's clock).
    flashes: Vec<(u8, f64)>,
    /// While set, the pads ignore presses: a pop-up is open, and a tap outside it only closes
    /// it.
    blocked: bool,
    /// The step levels, which give each pad its level zones.
    step_levels: StepLevels,
    /// How row names show; with pictures alone the pads have no names.
    row_labels: RowLabels,
    /// Which keys the kit playing has a sound for, once known.
    sounding: Option<[bool; 128]>,
}

impl Pads {
    /// Makes the pads ignore presses and keys while `blocked`. The caller sets it every frame
    /// before [`Pads::ui`], to whether a pop-up or dialog is open.
    pub(crate) fn set_blocked(&mut self, blocked: bool) {
        self.blocked = blocked;
    }

    /// Sets the step levels, which give the pads their level zones. Every frame, before
    /// [`Pads::ui`].
    pub(crate) fn set_step_levels(&mut self, levels: StepLevels) {
        self.step_levels = levels;
    }

    /// Sets how row names show. Every frame, before [`Pads::ui`].
    pub(crate) fn set_row_labels(&mut self, labels: RowLabels) {
        self.row_labels = labels;
    }

    /// Sets which keys the kit playing has a sound for. Every frame, before [`Pads::ui`].
    pub(crate) fn set_sounding(&mut self, keys: Option<[bool; 128]>) {
        self.sounding = keys;
    }

    /// Lights the pads that play `key`, from `now` (egui's clock) for [`FLASH_SECONDS`].
    pub(crate) fn flash(&mut self, key: u8, now: f64) {
        self.flashes.retain(|&(k, _)| k != key);
        self.flashes.push((key, now));
    }

    fn flash_at(&self, key: u8, now: f64) -> f32 {
        self.flashes
            .iter()
            .find(|&&(k, _)| k == key)
            .map(|&(_, at)| (1.0 - (now - at) / FLASH_SECONDS).clamp(0.0, 1.0) as f32)
            .unwrap_or(0.0)
    }

    /// Draws a pad for each of `project`'s rows in the rest of `ui`, and returns the hits made
    /// this frame, by finger, mouse or key. Each pad hit lights at once.
    pub(crate) fn ui(&mut self, ui: &mut egui::Ui, project: &Project) -> Vec<PadHit> {
        let area = ui.available_rect_before_wrap();
        let now = ui.input(|i| i.time);
        self.flashes.retain(|&(_, at)| now - at < FLASH_SECONDS);
        let rects = pad_rects(project.rows().len(), area);
        let response = ui.interact(area, egui::Id::unique("dm-pads"), Sense::click());
        let hits = if self.blocked {
            Vec::new()
        } else {
            self.hits(ui, project, &rects, &response)
        };
        for hit in &hits {
            self.flash(hit.key, now);
        }
        if !self.flashes.is_empty() {
            ui.ctx().request_repaint();
        }
        for (row, rect) in rects.iter().enumerate() {
            self.paint(ui, project, row, *rect, now);
        }
        hits
    }

    /// The presses this frame that land on a pad, and the keys that play one.
    fn hits(
        &self,
        ui: &egui::Ui,
        project: &Project,
        rects: &[Rect],
        response: &egui::Response,
    ) -> Vec<PadHit> {
        let rows = project.rows();
        let events = ui.input(|i| i.events.clone());
        // A key typed into a text box, such as a rename, plays nothing.
        let keyboard_free = !ui.ctx().egui_wants_keyboard_input();
        // Each finger that lands; the first also comes as a mouse press at the same place,
        // which is skipped.
        let touches: Vec<Pos2> = events
            .iter()
            .filter_map(|event| match event {
                egui::Event::Touch {
                    phase: egui::TouchPhase::Start,
                    pos,
                    ..
                } => Some(*pos),
                _ => None,
            })
            .collect();
        // A press on a window over the pads, such as a notice, is that window's.
        let layer = response.layer_id;
        let over_pads = |pos: Pos2| {
            response.rect.contains(pos) && ui.ctx().layer_id_at(pos).is_none_or(|l| l == layer)
        };
        let at = |pos: Pos2, touch: bool| -> Option<PadHit> {
            if !over_pads(pos) {
                return None;
            }
            let row = rects.iter().position(|r| r.contains(pos))?;
            let rect = rects[row];
            let from_top = (pos.y - rect.top()) / rect.height().max(1.0);
            Some(PadHit {
                row,
                key: rows.get(row)?.key,
                velocity: zone_velocity(self.step_levels, from_top),
                touch,
            })
        };
        let mut hits = Vec::new();
        for event in &events {
            match event {
                egui::Event::Touch {
                    phase: egui::TouchPhase::Start,
                    pos,
                    ..
                } => hits.extend(at(*pos, true)),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    ..
                } if !touches.iter().any(|t| t.distance(*pos) < 1.0) => {
                    hits.extend(at(*pos, false));
                }
                egui::Event::Key {
                    key,
                    pressed: true,
                    repeat: false,
                    modifiers,
                    ..
                } if keyboard_free && !modifiers.ctrl && !modifiers.alt && !modifiers.command => {
                    if let Some(row) = pad_for_key(*key)
                        && let Some(info) = rows.get(row)
                    {
                        hits.push(PadHit {
                            row,
                            key: info.key,
                            velocity: DEFAULT_VELOCITY,
                            touch: false,
                        });
                    }
                }
                _ => {}
            }
        }
        hits
    }

    /// One pad: the row's colour, its picture and, unless pictures alone show, its name. A pad
    /// whose row is silenced by mute or solo is faded and carries the row's badge. With the step
    /// levels on, faint lines mark the level zones.
    fn paint(&self, ui: &egui::Ui, project: &Project, row: usize, rect: Rect, now: f64) {
        let Some(info) = project.rows().get(row) else {
            return;
        };
        let painter = ui.painter();
        let visuals = ui.visuals();
        let family =
            crate::widgets::family_colour(dm_project::drum_family(info.key), visuals.dark_mode);
        let audible = project.audible(row);
        let fade = |c: Color32| {
            if audible {
                c
            } else {
                c.gamma_multiply(SILENT_FADE)
            }
        };
        let flash = self.flash_at(info.key, now);
        let base = visuals.widgets.inactive.bg_fill.lerp_to_gamma(family, 0.18);
        let fill = if flash > 0.0 {
            base.lerp_to_gamma(family, 0.8 * flash)
        } else {
            base
        };
        let radius = CornerRadius::same(10);
        painter.rect_filled(rect, radius, fade(fill));
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(2.0, fade(family)),
            StrokeKind::Inside,
        );
        let text = fade(visuals.text_color());
        self.paint_zones(ui, rect, text);

        // The picture above, the name under it.
        let inner = rect.shrink(8.0);
        let name_size = (rect.height() / 8.0).clamp(12.0, 18.0);
        let name = (self.row_labels != RowLabels::Pictures && inner.height() >= 3.0 * name_size)
            .then(|| {
                let font = FontId::proportional(name_size);
                let mut job = egui::text::LayoutJob::simple(
                    crate::drums::row_name(&info.name, info.key),
                    font,
                    text,
                    inner.width().max(1.0),
                );
                job.wrap.max_rows = 1;
                job.wrap.overflow_character = Some('…');
                painter.layout_job(job)
            });
        let name_height = name.as_ref().map_or(0.0, |g| g.size().y + 4.0);
        let picture_room =
            Rect::from_min_max(inner.min, Pos2::new(inner.max.x, inner.max.y - name_height));
        let side = picture_room.width().min(picture_room.height()).max(8.0);
        let picture = Rect::from_center_size(picture_room.center(), Vec2::splat(side));
        crate::pictures::paint(painter, picture, info.key, fade(family), text);
        if let Some(galley) = name {
            let at = Pos2::new(
                inner.center().x - galley.size().x / 2.0,
                inner.max.y - galley.size().y,
            );
            painter.galley(at, galley, text);
        }

        // Corners: the key that plays it on a desktop, top left; a badge for mute or solo and a
        // struck-through speaker for a drum the kit has no sound for, top right.
        if DESKTOP && let Some(hint) = key_hint(row) {
            painter.text(
                rect.left_top() + Vec2::new(8.0, 6.0),
                Align2::LEFT_TOP,
                hint,
                FontId::monospace(KEY_SIZE),
                visuals.weak_text_color(),
            );
        }
        let mut right = rect.right_top() + Vec2::new(-8.0, 6.0);
        let badge = if info.mute {
            Some(tr!("rows-badge-mute"))
        } else if info.solo {
            Some(tr!("rows-badge-solo"))
        } else {
            None
        };
        if let Some(badge) = badge {
            let used = painter.text(
                right,
                Align2::RIGHT_TOP,
                badge,
                FontId::proportional(15.0),
                visuals.warn_fg_color,
            );
            right.x = used.left() - 4.0;
        }
        let silent = self
            .sounding
            .is_some_and(|keys| !keys[usize::from(info.key.min(127))]);
        if silent {
            painter.text(
                right,
                Align2::RIGHT_TOP,
                crate::icons::SPEAKER_SLASH,
                FontId::proportional(15.0),
                visuals.warn_fg_color,
            );
        }
    }

    /// Faint lines across a pad between its level zones, while the step levels give more than
    /// one: one line for soft, two for loud and soft.
    fn paint_zones(&self, ui: &egui::Ui, rect: Rect, text: Color32) {
        let lines: &[f32] = match self.step_levels {
            StepLevels::OnOff => &[],
            StepLevels::Soft => &[2.0 / 3.0],
            StepLevels::LoudAndSoft => &[1.0 / 3.0, 2.0 / 3.0],
        };
        let stroke = Stroke::new(1.0, text.gamma_multiply(0.25));
        for &share in lines {
            let y = rect.top() + rect.height() * share;
            ui.painter().hline(rect.x_range().shrink(10.0), y, stroke);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(w: f32, h: f32) -> Rect {
        Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h))
    }

    #[test]
    fn the_view_cycles_and_is_kept_as_text() {
        let mut view = PadsView::default();
        assert_eq!(view, PadsView::Grid);
        let mut seen = Vec::new();
        for _ in 0..3 {
            view = view.next();
            seen.push(view);
            assert_eq!(PadsView::from_str(view.as_str()), view);
        }
        assert_eq!(seen, [PadsView::Half, PadsView::Full, PadsView::Grid]);
        assert_eq!(PadsView::from_str("anything else"), PadsView::Grid);
        assert_eq!(PadsView::from_str(" full\n"), PadsView::Full);
        assert!(!PadsView::Grid.shows_pads() && PadsView::Grid.shows_grid());
        assert!(PadsView::Half.shows_pads() && PadsView::Half.shows_grid());
        assert!(PadsView::Full.shows_pads() && !PadsView::Full.shows_grid());
    }

    #[test]
    fn pads_are_as_large_and_square_as_the_area_allows() {
        // A phone in portrait, half screen: about 344 by 330 points.
        assert_eq!(pad_grid(8, Vec2::new(344.0, 330.0)), (3, 3));
        // Full screen in portrait: two columns of tall pads would be thinner than three.
        assert_eq!(pad_grid(8, Vec2::new(344.0, 680.0)), (2, 4));
        // A wide, short area puts them in a line or two.
        assert_eq!(pad_grid(8, Vec2::new(900.0, 260.0)), (4, 2));
        assert_eq!(pad_grid(4, Vec2::new(1000.0, 200.0)), (4, 1));
        // A square area and a square number: a square grid.
        assert_eq!(pad_grid(9, Vec2::new(300.0, 300.0)), (3, 3));
        assert_eq!(pad_grid(1, Vec2::new(300.0, 200.0)), (1, 1));
        assert_eq!(pad_grid(0, Vec2::new(300.0, 200.0)), (0, 0));
    }

    #[test]
    fn pads_fill_the_area_in_row_order_and_centre_the_last_line() {
        let area = rect(3.0 * 100.0 + 2.0 * GAP, 2.0 * 100.0 + GAP);
        let rects = pad_rects(5, area);
        assert_eq!(rects.len(), 5);
        for r in &rects {
            assert!((r.width() - 100.0).abs() < 1e-3 && (r.height() - 100.0).abs() < 1e-3);
            assert!(area.expand(0.01).contains_rect(*r));
        }
        // The first line from the left, in order.
        assert_eq!(rects[0].min, Pos2::ZERO);
        assert!(rects[1].min.x > rects[0].max.x && rects[2].min.x > rects[1].max.x);
        // The last line's two pads sit in the middle.
        let left = rects[3].min.x - area.min.x;
        let right = area.max.x - rects[4].max.x;
        assert!((left - right).abs() < 1e-3, "{left} {right}");
        assert!(rects[3].min.y > rects[0].max.y);
        // No two pads overlap.
        for (i, a) in rects.iter().enumerate() {
            for b in &rects[i + 1..] {
                assert!(!a.intersects(*b) || a.intersect(*b).area() <= 0.0);
            }
        }
        assert!(pad_rects(0, area).is_empty());
    }

    #[test]
    fn half_screen_puts_the_grid_above_unless_its_rows_get_too_short() {
        // A phone in portrait and a desktop window: the grid above.
        let portrait = arrange(PadsView::Half, Vec2::new(344.0, 700.0), 8);
        assert_eq!(portrait, Arrangement::Stacked);
        assert_eq!(
            arrange(PadsView::Half, Vec2::new(944.0, 560.0), 8),
            Arrangement::Stacked
        );
        // A phone in landscape: beside it.
        assert_eq!(
            arrange(PadsView::Half, Vec2::new(760.0, 290.0), 8),
            Arrangement::Side
        );
        // Many rows on a tall screen still stack: beside would be narrower still.
        assert_eq!(
            arrange(PadsView::Half, Vec2::new(344.0, 700.0), 24),
            Arrangement::Stacked
        );
        assert_eq!(
            arrange(PadsView::Grid, Vec2::new(344.0, 700.0), 8),
            Arrangement::Grid
        );
        assert_eq!(
            arrange(PadsView::Full, Vec2::new(344.0, 700.0), 8),
            Arrangement::Pads
        );
    }

    #[test]
    fn the_grid_and_the_pads_share_the_area_without_overlap() {
        let area = Rect::from_min_size(Pos2::new(8.0, 60.0), Vec2::new(400.0, 600.0));
        for arrangement in [Arrangement::Stacked, Arrangement::Side] {
            let grid = grid_rect(arrangement, area).unwrap();
            let pads = pads_rect(arrangement, area).unwrap();
            assert!(area.contains_rect(grid) && area.contains_rect(pads));
            assert!(!grid.intersects(pads.shrink(0.5)), "{arrangement:?}");
            assert!(pads.width() > 100.0 && pads.height() > 100.0);
        }
        assert_eq!(grid_rect(Arrangement::Grid, area), Some(area));
        assert_eq!(pads_rect(Arrangement::Grid, area), None);
        assert_eq!(grid_rect(Arrangement::Pads, area), None);
        assert_eq!(pads_rect(Arrangement::Pads, area), Some(area));
    }

    #[test]
    fn keys_play_the_pads_in_keyboard_order() {
        assert_eq!(pad_for_key(egui::Key::Num1), Some(0));
        assert_eq!(pad_for_key(egui::Key::Num0), Some(9));
        assert_eq!(pad_for_key(egui::Key::Q), Some(10));
        assert_eq!(pad_for_key(egui::Key::P), Some(19));
        assert_eq!(pad_for_key(egui::Key::A), Some(20));
        assert_eq!(pad_for_key(egui::Key::M), Some(35));
        // Keys the app already uses play nothing.
        for key in [egui::Key::Space, egui::Key::Escape, egui::Key::Enter] {
            assert_eq!(pad_for_key(key), None);
        }
        assert_eq!(key_hint(0), Some("1"));
        assert_eq!(key_hint(10), Some("Q"));
        assert_eq!(key_hint(35), Some("M"));
        assert_eq!(key_hint(36), None);
        // Every row a project can have has a key, and no key plays two pads.
        assert!(KEYS.len() >= dm_project::MAX_ROWS);
        for (i, (key, _)) in KEYS.iter().enumerate() {
            assert_eq!(pad_for_key(*key), Some(i));
        }
    }

    #[test]
    fn the_step_levels_give_the_pads_level_zones() {
        for from_top in [0.0, 0.5, 1.0] {
            assert_eq!(zone_velocity(StepLevels::OnOff, from_top), DEFAULT_VELOCITY);
        }
        assert_eq!(zone_velocity(StepLevels::Soft, 0.1), DEFAULT_VELOCITY);
        assert_eq!(zone_velocity(StepLevels::Soft, 0.6), DEFAULT_VELOCITY);
        assert_eq!(zone_velocity(StepLevels::Soft, 0.8), SOFT_VELOCITY);
        assert_eq!(zone_velocity(StepLevels::LoudAndSoft, 0.1), ACCENT_VELOCITY);
        assert_eq!(
            zone_velocity(StepLevels::LoudAndSoft, 0.5),
            DEFAULT_VELOCITY
        );
        assert_eq!(zone_velocity(StepLevels::LoudAndSoft, 0.9), SOFT_VELOCITY);
        assert_eq!(zone_velocity(StepLevels::LoudAndSoft, 1.0), SOFT_VELOCITY);
        // Each velocity records as the level it stands for.
        assert_eq!(crate::record::level(SOFT_VELOCITY), SOFT_VELOCITY);
        assert_eq!(crate::record::level(DEFAULT_VELOCITY), DEFAULT_VELOCITY);
        assert_eq!(crate::record::level(ACCENT_VELOCITY), ACCENT_VELOCITY);
    }

    #[test]
    fn the_touch_delay_moves_a_hit_earlier() {
        let now = Instant::now() + Duration::from_secs(10);
        assert_eq!(
            hit_time(now, TOUCH_DELAY_SECONDS),
            now - Duration::from_secs_f64(TOUCH_DELAY_SECONDS)
        );
        assert_eq!(hit_time(now, 0.0), now);
        assert_eq!(hit_time(now, -1.0), now);
        assert_eq!(hit_time(now, f64::NAN), now);
        // At 120 BPM a step lasts 0.125 s: a delay of 0.0625 s moves the hit half a step back.
        // The engine works out the step from the time (see dm-audio's
        // `a_hit_moved_earlier_is_heard_that_much_earlier`).
        let delay = 0.0625;
        let moved = now - hit_time(now, delay);
        let step_seconds = 60.0 / 120.0 / 4.0;
        assert!((moved.as_secs_f64() / step_seconds - 0.5).abs() < 1e-9);
    }
}
