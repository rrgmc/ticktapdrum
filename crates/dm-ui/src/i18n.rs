//! Translations. Every piece of text the interface shows comes from a Fluent message file under
//! `locales/<language>/`, looked up with [`tr!`](crate::tr). The machinery, and the list of
//! languages, are `sm-locale`'s; the words are here.
//!
//! The language follows the system unless the person picks one in the ☰ menu. The choice is a
//! device setting, kept in the store.
//!
//! To add a language: add it to `sm_locale::Locale` (a songmachine-lib release), copy
//! `locales/en` to a folder named after its tag, translate every file, and list the folder in
//! `locale_files!`. The tests check that every language has the same messages with the same
//! variables.
//!
//! Message ids are kebab-case and start with the file's area, such as `menu-undo` in `menu.ftl`.

use std::sync::atomic::{AtomicU8, Ordering};

use sm_locale::Catalogs;
pub(crate) use sm_locale::FluentValue;
pub use sm_locale::Locale;

/// The language that best serves someone whose system asks for `tag`, such as `pt-PT`,
/// `en_US.UTF-8`, `PT` or `pt-BR-u-mu-celsius`. Only the language part decides: every
/// Portuguese gets Brazilian Portuguese, since it is the only Portuguese there is.
pub(crate) fn best_match(tag: &str) -> Option<Locale> {
    // POSIX tags carry an encoding or a modifier after the language and region.
    let tag = tag.split(['.', '@']).next().unwrap_or("");
    Locale::best_match(&tag.to_ascii_lowercase())
}

/// The first of the system's preferred languages that the interface is translated into.
/// Android has no reliable way to ask from here; its host passes the activity's language to
/// [`DrumApp::with_system_locale`](crate::DrumApp::with_system_locale) instead.
pub(crate) fn system_language() -> Option<Locale> {
    #[cfg(not(target_os = "android"))]
    {
        sys_locale::get_locales().find_map(|tag| best_match(&tag))
    }
    #[cfg(target_os = "android")]
    {
        None
    }
}

/// The language text is shown in, as an index into [`Locale::ALL`].
static CURRENT: AtomicU8 = AtomicU8::new(0);

/// Shows text in `locale` from now on.
pub(crate) fn set_language(locale: Locale) {
    let index = Locale::ALL.iter().position(|l| *l == locale).unwrap_or(0);
    CURRENT.store(index as u8, Ordering::Relaxed);
}

/// The language text is shown in.
pub fn language() -> Locale {
    Locale::ALL[CURRENT.load(Ordering::Relaxed) as usize]
}

/// Defines [`CATALOGS`], and for the tests [`resources`], from one list of the files every
/// language has.
macro_rules! locale_files {
    ($($file:literal),+ $(,)?) => {
        /// Every language's messages, each language's files joined into one source.
        static CATALOGS: Catalogs = Catalogs::new(
            "dm-ui",
            &[
                (
                    Locale::English,
                    concat!($(include_str!(concat!("../locales/en/", $file)), "\n"),+),
                ),
                (
                    Locale::BrazilianPortuguese,
                    concat!($(include_str!(concat!("../locales/pt-BR/", $file)), "\n"),+),
                ),
            ],
        );

        /// The message files of a language, in a fixed order, as (file name, contents).
        #[cfg(test)]
        pub(crate) fn resources(locale: Locale) -> Vec<(&'static str, &'static str)> {
            match locale {
                Locale::English => vec![
                    $(($file, include_str!(concat!("../locales/en/", $file)))),+
                ],
                Locale::BrazilianPortuguese => vec![
                    $(($file, include_str!(concat!("../locales/pt-BR/", $file)))),+
                ],
            }
        }
    };
}

locale_files!(
    "app.ftl",
    "strip.ftl",
    "menu.ftl",
    "projects.ftl",
    "rows.ftl",
    "drums.ftl",
    "song.ftl",
    "bars.ftl",
    "patterns.ftl",
    "grooves.ftl",
    "tempo.ftl",
    "sounds.ftl",
    "bank.ftl",
    "soundbank.ftl",
    "errors.ftl",
    "keyboard.ftl",
    "updates.ftl",
);

/// The message `id` in `locale`, with `args` filled in. A message that does not exist shows as
/// `⟦id⟧`, so a missing translation is visible rather than blank; the tests keep it from
/// happening.
pub(crate) fn tr_in(locale: Locale, id: &str, args: &[(&str, FluentValue<'_>)]) -> String {
    CATALOGS.get(locale).msg_with(id, args).into_owned()
}

/// The message `id` in the current language, with `args` filled in.
pub(crate) fn tr_args(id: &str, args: &[(&str, FluentValue<'_>)]) -> String {
    tr_in(language(), id, args)
}

/// The message `id` in the current language.
pub(crate) fn tr(id: &str) -> String {
    tr_args(id, &[])
}

/// The message with this id in the current language, as a `String`:
///
/// ```ignore
/// tr!("menu-undo")
/// tr!("bars-count", count = bars)
/// tr!("projects-saved", name = name.as_str())
/// ```
///
/// Argument names are written in snake_case and reach Fluent unchanged (`$count`, `$name`).
/// Numbers stay numbers, so Fluent can choose plural forms by them, and write decimals the
/// language's way.
macro_rules! tr {
    ($id:literal) => {
        $crate::i18n::tr($id)
    };
    ($id:literal, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::i18n::tr_args(
            $id,
            &[$((
                stringify!($name),
                ::std::convert::Into::<$crate::i18n::FluentValue<'_>>::into($value),
            )),+],
        )
    };
}

#[cfg(test)]
#[path = "i18n_tests.rs"]
mod tests;
