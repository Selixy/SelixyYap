use std::{
    borrow::Cow,
    cell::Cell,
    collections::HashMap,
    path::PathBuf,
    sync::{
        LazyLock, RwLock,
        atomic::{AtomicU8, Ordering},
    },
};

pub use crate::built_in::set_built_in;
use crate::{built_in::built_in, clock::DateFormat};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plural {
    One,
    OneOther,
    ZeroOneOther,
    Slavic,
    Polish,
    Czech,
    Lithuanian,
    Romanian,
}

impl Plural {
    pub fn index(self, n: u64) -> usize {
        let (m10, m100) = (n % 10, n % 100);
        match self {
            Self::One => 0,
            Self::OneOther => usize::from(n != 1),
            Self::ZeroOneOther => usize::from(n > 1),
            Self::Slavic => {
                if m10 == 1 && m100 != 11 {
                    0
                } else if (2..=4).contains(&m10) && !(10..20).contains(&m100) {
                    1
                } else {
                    2
                }
            }
            Self::Polish => {
                if n == 1 {
                    0
                } else if (2..=4).contains(&m10) && !(10..20).contains(&m100) {
                    1
                } else {
                    2
                }
            }
            Self::Czech => {
                if n == 1 {
                    0
                } else if (2..=4).contains(&n) {
                    1
                } else {
                    2
                }
            }
            Self::Lithuanian => {
                if m10 == 1 && !(11..20).contains(&m100) {
                    0
                } else if (2..=9).contains(&m10) && !(11..20).contains(&m100) {
                    1
                } else {
                    2
                }
            }
            Self::Romanian => {
                if n == 1 {
                    0
                } else if n == 0 || (1..20).contains(&m100) {
                    1
                } else {
                    2
                }
            }
        }
    }

    pub fn header(self) -> &'static str {
        match self {
            Self::One => "nplurals=1; plural=0;",
            Self::OneOther => "nplurals=2; plural=(n != 1);",
            Self::ZeroOneOther => "nplurals=2; plural=(n > 1);",
            Self::Slavic => {
                "nplurals=3; plural=(n%10==1 && n%100!=11 ? 0 : n%10>=2 && n%10<=4 && (n%100<10 || n%100>=20) ? 1 : 2);"
            }
            Self::Polish => {
                "nplurals=3; plural=(n==1 ? 0 : n%10>=2 && n%10<=4 && (n%100<10 || n%100>=20) ? 1 : 2);"
            }
            Self::Czech => "nplurals=3; plural=((n==1) ? 0 : (n>=2 && n<=4) ? 1 : 2);",
            Self::Lithuanian => {
                "nplurals=3; plural=(n%10==1 && (n%100<11 || n%100>19) ? 0 : n%10>=2 && n%10<=9 && (n%100<11 || n%100>19) ? 1 : 2);"
            }
            Self::Romanian => {
                "nplurals=3; plural=(n==1 ? 0 : (n==0 || (n%100 > 0 && n%100 < 20)) ? 1 : 2);"
            }
        }
    }
}

#[derive(Debug)]
pub struct Locale {
    pub code: &'static str,
    pub native: &'static str,
    pub english: &'static str,
    pub plural: Plural,
    pub dates: DateFormat,
}

macro_rules! locale {
    ($code:literal, $native:literal, $english:literal, $plural:ident, $dates:ident) => {
        Locale {
            code: $code,
            native: $native,
            english: $english,
            plural: Plural::$plural,
            dates: DateFormat::$dates,
        }
    };
}

const COUNT: usize = 32;

pub static LOCALES: [Locale; COUNT] = [
    locale!(
        "en-US",
        "English (US)",
        "English (US)",
        OneOther,
        MonthDayYear
    ),
    locale!(
        "en-GB",
        "English (UK)",
        "English (UK)",
        OneOther,
        DayMonthYear
    ),
    locale!("bg", "Български", "Bulgarian", OneOther, DayMonthYear),
    locale!("zh-CN", "中文", "Chinese (China)", One, YearMonthDay),
    locale!("zh-TW", "繁體中文", "Chinese (Taiwan)", One, YearMonthDay),
    locale!("hr", "Hrvatski", "Croatian", Slavic, DayMonthYear),
    locale!("cs", "Čeština", "Czech", Czech, DayMonthYear),
    locale!("da", "Dansk", "Danish", OneOther, DayMonthYear),
    locale!("nl", "Nederlands", "Dutch", OneOther, DayMonthYear),
    locale!("fi", "Suomi", "Finnish", OneOther, DayMonthYear),
    locale!(
        "fr",
        "Français",
        "French",
        ZeroOneOther,
        DayMonthYear
    ),
    locale!(
        "de",
        "Deutsch",
        "German",
        OneOther,
        DayMonthYear
    ),
    locale!("el", "Ελληνικά", "Greek", OneOther, DayMonthYear),
    locale!("hi", "हिन्दी", "Hindi", OneOther, DayMonthYear),
    locale!("hu", "Magyar", "Hungarian", OneOther, YearMonthDay),
    locale!("id", "Bahasa Indonesia", "Indonesian", One, DayMonthYear),
    locale!("it", "Italiano", "Italian", OneOther, DayMonthYear),
    locale!("ja", "日本語", "Japanese", One, YearMonthDay),
    locale!("ko", "한국어", "Korean", One, YearMonthDay),
    locale!("lt", "Lietuvių", "Lithuanian", Lithuanian, YearMonthDay),
    locale!("no", "Norsk", "Norwegian", OneOther, DayMonthYear),
    locale!("pl", "Polski", "Polish", Polish, DayMonthYear),
    locale!(
        "pt-BR",
        "Português (Brasil)",
        "Portuguese (Brazil)",
        ZeroOneOther,
        DayMonthYear
    ),
    locale!("ro", "Română", "Romanian", Romanian, DayMonthYear),
    locale!("ru", "Русский", "Russian", Slavic, DayMonthYear),
    locale!("es-ES", "Español", "Spanish", OneOther, DayMonthYear),
    locale!(
        "es-419",
        "Español (Latinoamérica)",
        "Spanish (Latin America)",
        OneOther,
        DayMonthYear
    ),
    locale!("sv-SE", "Svenska", "Swedish", OneOther, YearMonthDay),
    locale!("th", "ไทย", "Thai", One, DayMonthYear),
    locale!("tr", "Türkçe", "Turkish", OneOther, DayMonthYear),
    locale!("uk", "Українська", "Ukrainian", Slavic, DayMonthYear),
    locale!("vi", "Tiếng Việt", "Vietnamese", One, DayMonthYear),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Language(u8);

impl Language {
    pub const ENGLISH: Language = Language(0);

    pub const ALL: [Language; COUNT] = {
        let mut all = [Language(0); COUNT];
        let mut i = 0;
        while i < all.len() {
            all[i] = Language(i as u8);
            i += 1;
        }
        all
    };

    pub fn locale(self) -> &'static Locale {
        &LOCALES[usize::from(self.0).min(COUNT - 1)]
    }

    pub fn code(self) -> &'static str {
        self.locale().code
    }

    pub fn name(self) -> &'static str {
        self.locale().native
    }

    pub fn index(self) -> usize {
        usize::from(self.0)
    }

    pub fn is_english(self) -> bool {
        self.locale().code.starts_with("en")
    }

    pub fn is_offered(self) -> bool {
        let code = self.locale().code;
        code.starts_with("en")
            || lang_dir().join(code).join("LC_MESSAGES").is_dir()
            || built_in(code).is_some()
    }

    pub fn offered() -> Vec<Language> {
        Self::ALL.into_iter().filter(|l| l.is_offered()).collect()
    }

    pub fn from_code(code: &str) -> Option<Language> {
        Self::ALL
            .into_iter()
            .find(|language| language.code().eq_ignore_ascii_case(code))
    }

    pub fn from_tag(tag: &str) -> Option<Language> {
        let tag = tag.split(['.', '@']).next()?.replace('_', "-");
        let mut parts = tag.split('-').map(str::to_ascii_lowercase);
        let language = parts.next()?;
        let rest: Vec<String> = parts.collect();
        let has = |part: &str| rest.iter().any(|p| p == part);
        let code = match language.as_str() {
            "en" if has("gb") || has("au") || has("nz") || has("ie") || has("za") || has("in") => {
                "en-GB"
            }
            "en" => "en-US",
            "zh" if has("hant") || has("tw") || has("hk") || has("mo") => "zh-TW",
            "zh" => "zh-CN",
            "pt" => "pt-BR",
            "es" if rest.is_empty() || has("es") => "es-ES",
            "es" => "es-419",
            "nb" | "nn" | "no" => "no",
            "sv" => "sv-SE",
            other => return Self::from_code(other),
        };
        Self::from_code(code)
    }

    pub fn system() -> Language {
        sys_locale::get_locale()
            .and_then(|tag| Self::from_tag(&tag))
            .filter(|language| language.is_offered())
            .unwrap_or(Self::ENGLISH)
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

thread_local! {
    static PINNED: Cell<Option<u8>> = const { Cell::new(None) };
}

pub fn pin_language(language: Option<Language>) {
    PINNED.with(|pinned| pinned.set(language.map(|language| language.0)));
}

pub fn set_language(language: Language) {
    if self::language() != language {
        CATALOGS.write().unwrap_or_else(|error| error.into_inner()).clear();
        crate::i18n_plugins::reload();
    }
    PINNED.with(|pinned| {
        if pinned.get().is_some() {
            pinned.set(Some(language.0));
        } else {
            CURRENT.store(language.0, Ordering::Relaxed);
        }
    });
}

pub fn language() -> Language {
    let index = PINNED
        .with(Cell::get)
        .unwrap_or_else(|| CURRENT.load(Ordering::Relaxed));
    Language(index.min(COUNT as u8 - 1))
}

static LANG_DIR: RwLock<Option<PathBuf>> = RwLock::new(None);

pub fn lang_dir() -> PathBuf {
    LANG_DIR
        .read()
        .unwrap_or_else(|error| error.into_inner())
        .clone()
        .unwrap_or_else(|| PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../translations")))
}

pub fn set_lang_dir(dir: PathBuf) {
    *LANG_DIR.write().unwrap_or_else(|error| error.into_inner()) = Some(dir);
    CATALOGS.write().unwrap_or_else(|error| error.into_inner()).clear();
}

struct Catalog {
    forms: HashMap<String, &'static [&'static str]>,
}

static CATALOGS: LazyLock<RwLock<HashMap<String, Catalog>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

fn read_catalog(code: &str) -> Catalog {
    let path = lang_dir().join(code).join("LC_MESSAGES").join("selixyyap-ui.po");
    let text = std::fs::read_to_string(path)
        .map(Cow::Owned)
        .unwrap_or_else(|_| Cow::Borrowed(built_in(code).unwrap_or_default()));
    let forms = parse_po(&text)
        .into_iter()
        .map(|(text, forms)| {
            let leaked: Vec<&'static str> = forms
                .into_iter()
                .map(|form| &*Box::leak(form.into_boxed_str()))
                .collect();
            (text, &*Box::leak(leaked.into_boxed_slice()))
        })
        .collect();
    Catalog { forms }
}

pub fn load_current() {
    for code in [language().code(), "en"] {
        let catalog = read_catalog(code);
        CATALOGS.write().unwrap_or_else(|error| error.into_inner()).insert(code.to_owned(), catalog);
    }
}

fn lookup_code(code: &str, context: Option<&str>, text: &str) -> Option<&'static [&'static str]> {
    if text.is_empty() {
        return None;
    }
    let find = |catalog: &Catalog| match context {
        None => catalog.forms.get(text).copied(),
        Some(_) => catalog.forms.get(&key(context, text)).copied(),
    };
    {
        let catalogs = CATALOGS.read().unwrap_or_else(|error| error.into_inner());
        if let Some(catalog) = catalogs.get(code) {
            return find(catalog);
        }
    }
    let catalog = read_catalog(code);
    let found = find(&catalog);
    CATALOGS.write().unwrap_or_else(|error| error.into_inner()).insert(code.to_owned(), catalog);
    found
}

fn lookup(language: Language, context: Option<&str>, text: &str) -> Option<&'static [&'static str]> {
    lookup_code(language.code(), context, text)
}

fn key(context: Option<&str>, text: &str) -> String {
    match context {
        Some(context) => format!("{context}\x04{text}"),
        None => text.to_owned(),
    }
}

pub const fn later(text: &'static str) -> &'static str {
    text
}

pub fn tr(text: &'static str) -> &'static str {
    tr_in(language(), text)
}

pub fn tr_in(language: Language, text: &'static str) -> &'static str {
    let in_files = |code: &str| {
        lookup_code(code, None, text)
            .and_then(|forms| forms.first().copied())
            .or_else(|| crate::i18n_plugins::text(code, text))
    };
    in_files(language.code())
        .or_else(|| in_files("en"))
        .unwrap_or(text)
}

pub fn tr_ctx(context: &'static str, text: &'static str) -> &'static str {
    tr_ctx_in(language(), context, text)
}

pub fn tr_ctx_in(language: Language, context: &'static str, text: &'static str) -> &'static str {
    lookup_code(language.code(), Some(context), text)
        .or_else(|| lookup_code("en", Some(context), text))
        .and_then(|forms| forms.first().copied())
        .unwrap_or(text)
}

pub fn fill(text: &str, values: &[&dyn std::fmt::Display]) -> String {
    let mut out = String::with_capacity(text.len() + 16);
    let mut next = 0;
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            out.push_str(&rest[open..]);
            return out;
        };
        let name = &after[..close];
        let place = if name.is_empty() {
            next += 1;
            Some(next - 1)
        } else {
            name.parse::<usize>().ok()
        };
        match place.and_then(|place| values.get(place)) {
            Some(value) => out.push_str(&value.to_string()),
            None => out.push_str(&rest[open..open + close + 2]),
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

pub fn trn(one: &'static str, other: &'static str, n: usize) -> String {
    trn_in(language(), one, other, n)
}

pub fn started_by(name: &str) -> String {
    format!("{} {name}", tr("header_popovers.started_by").trim_end())
}

pub fn trn_in(language: Language, one: &'static str, other: &'static str, n: usize) -> String {
    let index = language.locale().plural.index(n as u64);
    let english = if n == 1 { one } else { other };
    let form = lookup(language, None, one)
        .and_then(|forms| forms.get(index).copied())
        .unwrap_or(english);
    form.replace("{n}", &n.to_string())
}

pub(crate) fn parse_po(po: &str) -> HashMap<String, Vec<String>> {
    #[derive(Clone, Copy, PartialEq)]
    enum Field {
        None,
        Context,
        Id,
        Plural,
        Str(usize),
    }
    let mut entries = HashMap::new();
    let mut context = None::<String>;
    let mut id = String::new();
    let mut forms: Vec<String> = Vec::new();
    let mut field = Field::None;
    let mut fuzzy = false;
    let mut has_id = false;

    let mut finish = |context: &mut Option<String>,
                      id: &mut String,
                      forms: &mut Vec<String>,
                      fuzzy: &mut bool,
                      has_id: &mut bool| {
        if *has_id && !id.is_empty() && !*fuzzy && forms.iter().any(|form| !form.is_empty()) {
            let key = key(context.as_deref(), id);
            entries.insert(key, std::mem::take(forms));
        }
        *context = None;
        id.clear();
        forms.clear();
        *fuzzy = false;
        *has_id = false;
    };

    for line in po.lines() {
        let line = line.trim();
        if line.is_empty() {
            finish(&mut context, &mut id, &mut forms, &mut fuzzy, &mut has_id);
            field = Field::None;
        } else if let Some(flags) = line.strip_prefix("#,") {
            fuzzy |= flags.contains("fuzzy");
        } else if line.starts_with('#') {
        } else if let Some(rest) = line.strip_prefix("msgctxt ") {
            if field != Field::None && has_id {
                finish(&mut context, &mut id, &mut forms, &mut fuzzy, &mut has_id);
            }
            context = Some(unquote(rest));
            field = Field::Context;
        } else if let Some(rest) = line.strip_prefix("msgid_plural ") {
            let _ = rest;
            field = Field::Plural;
        } else if let Some(rest) = line.strip_prefix("msgid ") {
            if field != Field::Context && has_id {
                finish(&mut context, &mut id, &mut forms, &mut fuzzy, &mut has_id);
            }
            id = unquote(rest);
            has_id = true;
            field = Field::Id;
        } else if let Some(rest) = line.strip_prefix("msgstr[") {
            let Some((index, text)) = rest.split_once("] ") else {
                continue;
            };
            let index: usize = index.parse().unwrap_or(0);
            if forms.len() <= index {
                forms.resize(index + 1, String::new());
            }
            forms[index] = unquote(text);
            field = Field::Str(index);
        } else if let Some(rest) = line.strip_prefix("msgstr ") {
            forms = vec![unquote(rest)];
            field = Field::Str(0);
        } else if line.starts_with('"') {
            let more = unquote(line);
            match field {
                Field::Context => context.get_or_insert_with(String::new).push_str(&more),
                Field::Id => id.push_str(&more),
                Field::Str(index) => {
                    if let Some(form) = forms.get_mut(index) {
                        form.push_str(&more);
                    }
                }
                Field::Plural | Field::None => {}
            }
        }
    }
    finish(&mut context, &mut id, &mut forms, &mut fuzzy, &mut has_id);
    entries
}

fn unquote(literal: &str) -> String {
    let literal = literal.trim();
    let inner = literal
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap_or(literal);
    let mut text = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            text.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => text.push('\n'),
            Some('t') => text.push('\t'),
            Some('r') => text.push('\r'),
            Some('"') => text.push('"'),
            Some('\\') => text.push('\\'),
            Some(other) => {
                text.push('\\');
                text.push(other);
            }
            None => text.push('\\'),
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_puts_values_in_by_order_or_place() {
        assert_eq!(fill("Kick {}", &[&"Sam"]), "Kick Sam");
        assert_eq!(fill("{} of {}", &[&2, &5]), "2 of 5");
        assert_eq!(fill("{1} von {0}", &[&5, &2]), "2 von 5");
        assert_eq!(fill("{name} stays", &[&1]), "{name} stays");
        assert_eq!(fill("open {", &[&1]), "open {");
    }

    fn german() -> Language {
        Language::from_code("de").unwrap()
    }

    #[test]
    fn there_are_discords_thirty_two_languages() {
        let mut codes: Vec<&str> = LOCALES.iter().map(|l| l.code).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), 32);
        assert_eq!(Language::ALL.len(), 32);
        assert_eq!(Language::ENGLISH.code(), "en-US");
        assert!(Language::ENGLISH.is_english());
        assert_eq!(german().name(), "Deutsch");
        assert_eq!(Language::from_code("PT-br").unwrap().code(), "pt-BR");
    }

    #[test]
    fn the_settings_offer_english_and_what_is_translated() {
        let offered: Vec<&str> = Language::offered()
            .into_iter()
            .map(Language::code)
            .collect();
        assert!(offered.contains(&"en-US") && offered.contains(&"fr"), "{offered:?}");
        assert!(!Language::from_code("ko").unwrap().is_offered() || lang_dir().join("ko").is_dir());
        assert_eq!(
            tr_in(Language::from_code("es-ES").unwrap(), "Activity"),
            "Activity"
        );
    }

    #[test]
    fn locale_tags_find_the_closest_language() {
        let code = |tag| Language::from_tag(tag).map(Language::code);
        assert_eq!(code("en_US.UTF-8"), Some("en-US"));
        assert_eq!(code("en-AU"), Some("en-GB"));
        assert_eq!(code("de_AT"), Some("de"));
        assert_eq!(code("pt-PT"), Some("pt-BR"));
        assert_eq!(code("es"), Some("es-ES"));
        assert_eq!(code("es-MX"), Some("es-419"));
        assert_eq!(code("zh-Hant-HK"), Some("zh-TW"));
        assert_eq!(code("zh_CN"), Some("zh-CN"));
        assert_eq!(code("nb_NO"), Some("no"));
        assert_eq!(code("sv"), Some("sv-SE"));
        assert_eq!(code("xx"), None);
    }

    #[test]
    fn plural_forms_count_as_each_language_does() {
        assert_eq!(Plural::OneOther.index(1), 0);
        assert_eq!(Plural::OneOther.index(0), 1);
        assert_eq!(Plural::ZeroOneOther.index(0), 0);
        assert_eq!(Plural::ZeroOneOther.index(2), 1);
        assert_eq!(Plural::One.index(7), 0);
        let ru: Vec<usize> = [1, 2, 5, 11, 21, 22]
            .map(|n| Plural::Slavic.index(n))
            .into();
        assert_eq!(ru, [0, 1, 2, 2, 0, 1]);
        let pl: Vec<usize> = [1, 2, 5, 12, 22, 25]
            .map(|n| Plural::Polish.index(n))
            .into();
        assert_eq!(pl, [0, 1, 2, 2, 1, 2]);
        let cs: Vec<usize> = [1, 3, 5, 0].map(|n| Plural::Czech.index(n)).into();
        assert_eq!(cs, [0, 1, 2, 2]);
        let lt: Vec<usize> = [1, 2, 10, 11, 21]
            .map(|n| Plural::Lithuanian.index(n))
            .into();
        assert_eq!(lt, [0, 1, 2, 2, 0]);
        let ro: Vec<usize> = [1, 0, 7, 20, 21].map(|n| Plural::Romanian.index(n)).into();
        assert_eq!(ro, [0, 1, 1, 2, 2]);
    }

    #[test]
    fn a_po_file_gives_texts_forms_and_contexts() {
        let po = r#"
msgid ""
msgstr ""
"Plural-Forms: nplurals=2; plural=(n != 1);\n"

#: src/x.rs:1
msgid "Hello"
msgstr "Hallo"

msgctxt "month"
msgid "May"
msgstr "Mai"

#, fuzzy
msgid "Fuzzy"
msgstr "Unsicher"

msgid "Untranslated"
msgstr ""

msgid "{n} file"
msgid_plural "{n} files"
msgstr[0] "{n} Datei"
msgstr[1] "{n} Dateien"

msgid "Two "
"lines \"quoted\"\n"
msgstr "Zwei "
"Zeilen"
"#;
        let entries = parse_po(po);
        assert_eq!(entries["Hello"], ["Hallo"]);
        assert_eq!(entries["month\x04May"], ["Mai"]);
        assert!(!entries.contains_key("Fuzzy"));
        assert!(!entries.contains_key("Untranslated"));
        assert_eq!(entries["{n} file"], ["{n} Datei", "{n} Dateien"]);
        assert_eq!(entries["Two lines \"quoted\"\n"], ["Zwei Zeilen"]);
        assert_eq!(entries.len(), 4);
    }

    #[test]
    fn untranslated_texts_read_in_english() {
        assert_eq!(
            tr_in(german(), "No such text anywhere"),
            "No such text anywhere"
        );
        assert_eq!(tr_in(Language::ENGLISH, "Activity"), "Activity");
        assert_eq!(
            trn_in(
                Language::ENGLISH,
                "{n} mutual friend",
                "{n} mutual friends",
                1
            ),
            "1 mutual friend"
        );
        assert_eq!(
            trn_in(
                Language::ENGLISH,
                "{n} mutual friend",
                "{n} mutual friends",
                5
            ),
            "5 mutual friends"
        );
    }

    #[test]
    fn a_pinned_language_stays_on_its_thread() {
        let german = german();
        std::thread::spawn(move || {
            pin_language(Some(german));
            assert_eq!(language(), german);
            set_language(Language::ENGLISH);
            assert_eq!(language(), Language::ENGLISH);
            set_language(german);
            assert_eq!(tr("common.activity"), tr_in(german, "common.activity"));
        })
        .join()
        .unwrap();
        assert_eq!(language(), Language::ENGLISH, "the process's is unchanged");
    }

    #[test]
    fn names_and_counts_fill_in() {
        assert_eq!(fill(tr("common.message_2"), &[&"sam"]), "Message @sam");
        assert_eq!(fill(tr("composer.message"), &[&"dev"]), "Message #dev");
        assert_eq!(fill(tr("common.0_and_1"), &[&"a", &"b"]), "a and b");
    }

    #[test]
    fn every_translation_file_reads() {
        for folder in std::fs::read_dir(lang_dir()).expect("the lang folder").flatten() {
            let code = folder.file_name().to_string_lossy().into_owned();
            let path = folder.path().join("LC_MESSAGES").join("selixyyap-ui.po");
            let Ok(po) = std::fs::read_to_string(&path) else {
                continue;
            };
            let entries = parse_po(&po);
            let english_file = std::fs::read_to_string(lang_dir().join("en").join("LC_MESSAGES").join("selixyyap-ui.po")).unwrap_or_default();
            let english_forms = parse_po(&english_file);
            for (text, forms) in &entries {
                let Some(english) = english_forms.get(text).and_then(|forms| forms.first()) else {
                    continue;
                };
                let english = english.as_str();
                let placeholders = |s: &str| {
                    let mut found: Vec<String> = s
                        .split('{')
                        .skip(1)
                        .filter_map(|rest| rest.split_once('}').map(|(name, _)| name.to_owned()))
                        .collect();
                    found.sort();
                    found
                };
                let counted = forms.len() > 1;
                for form in forms.iter().filter(|form| !form.is_empty()) {
                    let (found, wanted) = (placeholders(form), placeholders(english));
                    let fine = if counted {
                        found.iter().all(|name| wanted.contains(name))
                    } else {
                        found == wanted
                    };
                    assert!(
                        fine,
                        "{}: placeholders of {english:?} differ in {form:?}",
                        code
                    );
                }
            }
        }
    }
}
