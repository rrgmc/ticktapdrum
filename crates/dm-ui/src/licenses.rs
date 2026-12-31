//! The Licenses dialog, from the menu's Settings: the license of the app, and those of the
//! libraries, fonts and beats in it, which ask that their text goes with every copy.
//!
//! `tools/licenses/licenses.py` collects the texts, and CI checks that they are up to date.

use egui::{CollapsingHeader, RichText};

/// The texts of others: parts divided by [`SEPARATOR`], each a line of names, an empty line and
/// the text.
const OTHERS: &str = include_str!("../assets/licenses.txt");
const SEPARATOR: &str = "\n\n%%\n\n";
const OWN: &str = include_str!("../../../LICENSE");
/// How many names a closed entry shows before it only counts the rest.
const NAMES_SHOWN: usize = 3;
/// A line at least this long was broken to fit a page, so the next line goes on with it.
const FULL_LINE: usize = 55;

/// The names a text is for, such as "egui, epaint", and the text.
fn others() -> impl Iterator<Item = (&'static str, &'static str)> {
    OTHERS
        .split(SEPARATOR)
        .filter_map(|part| part.split_once("\n\n"))
}

/// The dialog's contents.
pub(crate) fn contents(ui: &mut egui::Ui) {
    ui.label(tr!("menu-licenses-about"));
    ui.add_space(8.0);
    entry(ui, "TickTapDrum", OWN);
    ui.separator();
    for (names, text) in others() {
        entry(ui, names, text);
    }
}

/// One text, which opens with a tap on the names it is for.
fn entry(ui: &mut egui::Ui, names: &str, text: &str) {
    let all: Vec<&str> = names.split(", ").collect();
    let mut title = all[..all.len().min(NAMES_SHOWN)].join(", ");
    if all.len() > NAMES_SHOWN {
        title = format!("{title} +{}", all.len() - NAMES_SHOWN);
    }
    CollapsingHeader::new(RichText::new(title))
        .id_salt((names, text.len()))
        .show(ui, |ui| {
            if all.len() > NAMES_SHOWN {
                ui.label(RichText::new(names).strong());
            }
            ui.label(RichText::new(unwrapped(text)).small());
        });
}

/// The text without the line breaks that only fit it to a page, so that it fits a phone too.
fn unwrapped(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut full = false;
    for line in text.lines() {
        let words = line.trim();
        if full && !words.is_empty() {
            result.push(' ');
        } else if !result.is_empty() {
            result.push('\n');
        }
        result.push_str(words);
        full = words.chars().count() >= FULL_LINE;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_has_names_and_a_text() {
        assert_eq!(others().count(), OTHERS.split(SEPARATOR).count());
        for (names, text) in others() {
            assert!(!names.is_empty() && !names.contains('\n'), "{names}");
            assert!(text.trim().len() > 100, "{names}");
        }
    }

    #[test]
    fn the_fonts_and_the_toolkit_are_there() {
        let names: Vec<&str> = others().flat_map(|(names, _)| names.split(", ")).collect();
        for name in [
            "Phosphor Icons",
            "Ubuntu Light (font)",
            "egui",
            "rustysynth",
        ] {
            assert!(names.contains(&name), "{name}");
        }
    }

    #[test]
    fn only_page_breaks_go() {
        let long = "x".repeat(FULL_LINE);
        assert_eq!(
            unwrapped(&format!(
                "MIT License\n\nCopyright A\nCopyright B\n\n{long}\n  end.\nNext"
            )),
            format!("MIT License\n\nCopyright A\nCopyright B\n\n{long} end.\nNext")
        );
    }
}
