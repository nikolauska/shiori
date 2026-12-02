//! The UI's translations (decision I47), written in Fluent: one `.ftl` file
//! per language under `locales/`, built into the binary.
//!
//! Text is looked up by message id with `t!`. A message missing from the
//! chosen language falls back to English, so a translation that lags behind
//! shows English rather than an id. The tests check that every id the code
//! uses exists in every language.

use std::sync::LazyLock;
use std::sync::atomic::{AtomicU8, Ordering};

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentResource, FluentValue};
use unic_langid::LanguageIdentifier;

pub use fluent_bundle::FluentArgs;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    English,
    Finnish,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::English, Language::Finnish];

    /// The code stored in `settings.toml`.
    pub fn code(self) -> &'static str {
        match self {
            Language::English => "en",
            Language::Finnish => "fi",
        }
    }

    /// The language from a code or a system locale such as "fi-FI" or
    /// "fi_FI.UTF-8": only the language part decides.
    pub fn from_code(code: &str) -> Option<Self> {
        let language = code.split(['-', '_', '.', '@']).next()?;
        Self::ALL
            .into_iter()
            .find(|l| l.code().eq_ignore_ascii_case(language))
    }

    /// The language's name in itself, so someone who cannot read the
    /// current language still finds their own.
    pub fn native_name(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::Finnish => "Suomi",
        }
    }

    fn source(self) -> &'static str {
        match self {
            Language::English => include_str!("../locales/en.ftl"),
            Language::Finnish => include_str!("../locales/fi.ftl"),
        }
    }
}

/// The first of the system's preferred languages that Shiori has, else
/// English.
pub fn system_language() -> Language {
    sys_locale::get_locales()
        .find_map(|locale| Language::from_code(&locale))
        .unwrap_or(Language::English)
}

/// The language for a stored setting: `None` follows the system.
pub fn language_for_setting(code: Option<&str>) -> Language {
    code.and_then(Language::from_code)
        .unwrap_or_else(system_language)
}

static ACTIVE: AtomicU8 = AtomicU8::new(0);

pub fn set_language(language: Language) {
    ACTIVE.store(language as u8, Ordering::Relaxed);
}

pub fn language() -> Language {
    match ACTIVE.load(Ordering::Relaxed) {
        1 => Language::Finnish,
        _ => Language::English,
    }
}

static BUNDLES: LazyLock<Vec<FluentBundle<FluentResource>>> =
    LazyLock::new(|| Language::ALL.into_iter().map(bundle).collect());

fn bundle(language: Language) -> FluentBundle<FluentResource> {
    let id: LanguageIdentifier = language.code().parse().expect("a valid language code");
    let mut bundle = FluentBundle::new_concurrent(vec![id]);
    // The marks Fluent puts around inserted values keep right-to-left text
    // apart; Shiori has no right-to-left language, and the marks would show
    // as stray boxes in some fonts.
    bundle.set_use_isolating(false);
    let resource = FluentResource::try_new(language.source().to_owned()).unwrap_or_else(
        |(resource, errors)| {
            tracing::error!("Errors in the {} translation: {errors:?}", language.code());
            resource
        },
    );
    if let Err(errors) = bundle.add_resource(resource) {
        tracing::error!("Duplicate {} messages: {errors:?}", language.code());
    }
    bundle
}

/// The text of message `id` in the active language. Use `t!` instead, which
/// also takes the arguments.
pub fn translate(id: &str, args: Option<&FluentArgs>) -> String {
    translate_in(language(), id, args)
}

fn translate_in(active: Language, id: &str, args: Option<&FluentArgs>) -> String {
    for language in [active, Language::English] {
        let bundle = &BUNDLES[language as usize];
        let Some(pattern) = bundle.get_message(id).and_then(|m| m.value()) else {
            continue;
        };
        let mut errors = Vec::new();
        let text = bundle.format_pattern(pattern, args, &mut errors);
        if !errors.is_empty() {
            tracing::warn!("Translation {id} ({}): {errors:?}", language.code());
        }
        return text.into_owned();
    }
    tracing::warn!("No translation for {id}");
    id.to_owned()
}

/// A value passed to a message: text, or a number that can pick a plural
/// form.
pub trait IntoArg {
    fn into_arg(self) -> FluentValue<'static>;
}

impl IntoArg for String {
    fn into_arg(self) -> FluentValue<'static> {
        FluentValue::from(self)
    }
}

impl IntoArg for &str {
    fn into_arg(self) -> FluentValue<'static> {
        FluentValue::from(self.to_owned())
    }
}

impl IntoArg for &&str {
    fn into_arg(self) -> FluentValue<'static> {
        FluentValue::from((*self).to_owned())
    }
}

impl IntoArg for &String {
    fn into_arg(self) -> FluentValue<'static> {
        FluentValue::from(self.clone())
    }
}

macro_rules! number_args {
    ($($t:ty),*) => {$(
        impl IntoArg for $t {
            fn into_arg(self) -> FluentValue<'static> {
                FluentValue::from(self)
            }
        }
    )*};
}
number_args!(u8, u16, u32, u64, usize, i8, i16, i32, i64);

/// A decimal number as the active language writes it: "7.5" in English,
/// "7,5" in Finnish.
pub fn decimal(value: f64, digits: usize) -> String {
    decimal_in(language(), value, digits)
}

fn decimal_in(language: Language, value: f64, digits: usize) -> String {
    let text = format!("{value:.digits$}");
    match language {
        Language::Finnish => text.replace('.', ","),
        Language::English => text,
    }
}

/// The text of a message, in the active language:
/// `t!("stats-title")`, or with arguments `t!("episode-count", count = n)`.
#[macro_export]
macro_rules! t {
    ($id:literal) => {
        $crate::i18n::translate($id, None)
    };
    ($id:literal, $($name:ident = $value:expr),+ $(,)?) => {{
        let mut args = $crate::i18n::FluentArgs::new();
        $(args.set(stringify!($name), $crate::i18n::IntoArg::into_arg($value));)+
        $crate::i18n::translate($id, Some(&args))
    }};
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::Path;

    use super::*;

    /// The message ids of a language: lines starting with a name and "=".
    /// Parsing it fully as well catches syntax errors.
    fn ids(language: Language) -> BTreeSet<String> {
        if let Err((_, errors)) = FluentResource::try_new(language.source().to_owned()) {
            panic!("{} does not parse: {errors:?}", language.code());
        }
        let ids: Vec<String> = language
            .source()
            .lines()
            .filter(|line| line.starts_with(|c: char| c.is_ascii_alphabetic()))
            .filter_map(|line| line.split_once('='))
            .map(|(id, _)| id.trim().to_owned())
            .collect();
        let unique: BTreeSet<String> = ids.iter().cloned().collect();
        assert_eq!(
            unique.len(),
            ids.len(),
            "{} repeats a message",
            language.code()
        );
        unique
    }

    /// Every message id passed to `t!` in the crate's sources.
    fn used_ids() -> BTreeSet<String> {
        fn walk(dir: &Path, out: &mut BTreeSet<String>) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(&path, out);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    let text = std::fs::read_to_string(&path).unwrap();
                    for (start, _) in text.match_indices("t!(") {
                        // Not the end of `format!(` or another macro.
                        let before = text[..start].chars().next_back();
                        if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                            continue;
                        }
                        // rustfmt moves a long call's id to the next line.
                        let Some(rest) = text[start + 3..].trim_start().strip_prefix('"') else {
                            continue;
                        };
                        let id = &rest[..rest.find('"').unwrap()];
                        // Skips this test's own search text.
                        if !id.is_empty()
                            && id
                                .chars()
                                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
                        {
                            out.insert(id.to_owned());
                        }
                    }
                }
            }
        }
        let mut out = BTreeSet::new();
        walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut out);
        out
    }

    #[test]
    fn every_language_has_exactly_the_messages_the_code_uses() {
        let used = used_ids();
        let english = ids(Language::English);
        let missing: Vec<_> = used.difference(&english).collect();
        assert!(missing.is_empty(), "not in en.ftl: {missing:?}");
        let unused: Vec<_> = english.difference(&used).collect();
        assert!(unused.is_empty(), "in en.ftl but not used: {unused:?}");
        for language in Language::ALL {
            let other = ids(language);
            let missing: Vec<_> = english.difference(&other).collect();
            assert!(
                missing.is_empty(),
                "{}: missing {missing:?}",
                language.code()
            );
            let extra: Vec<_> = other.difference(&english).collect();
            assert!(
                extra.is_empty(),
                "{}: not in English {extra:?}",
                language.code()
            );
        }
    }

    // The active language is global; switching it here would race with
    // other tests that read English text, so these name the language.
    #[test]
    fn plurals_and_fallback_follow_the_language() {
        let count = |language, n: u32| {
            let mut args = FluentArgs::new();
            args.set("count", n.into_arg());
            translate_in(language, "episode-count", Some(&args))
        };
        assert_eq!(count(Language::Finnish, 1), "1 jakso");
        assert_eq!(count(Language::Finnish, 3), "3 jaksoa");
        assert_eq!(count(Language::English, 1), "1 episode");
        assert_eq!(count(Language::English, 3), "3 episodes");
        assert_eq!(decimal_in(Language::Finnish, 7.75, 1), "7,8");
        assert_eq!(decimal_in(Language::English, 7.75, 1), "7.8");
        assert_eq!(
            translate_in(Language::Finnish, "no-such-message", None),
            "no-such-message"
        );
    }

    #[test]
    fn locale_codes_match_by_language() {
        assert_eq!(Language::from_code("fi_FI.UTF-8"), Some(Language::Finnish));
        assert_eq!(Language::from_code("en-US"), Some(Language::English));
        assert_eq!(Language::from_code("de-DE"), None);
        assert_eq!(language_for_setting(Some("fi")), Language::Finnish);
    }
}
