// Finds hunspell dictionaries on the system and reads a language's rules and words.
use std::{
    env, fs,
    path::{Path, PathBuf},
};

const PREFERRED: [(&str, &str); 6] = [
    ("en", "en_US"),
    ("fr", "fr_FR"),
    ("de", "de_DE"),
    ("es", "es_ES"),
    ("pt", "pt_PT"),
    ("it", "it_IT"),
];

fn folders() -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = Vec::new();
    if let Some(folder) = env::var_os("SELIXYYAP_DICTIONARIES") {
        folders.extend(env::split_paths(&folder));
    }
    let data = env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    for share in data.split(':').filter(|share| !share.is_empty()) {
        for name in ["hunspell", "myspell", "myspell/dicts"] {
            folders.push(Path::new(share).join(name));
        }
    }
    if let Some(home) = env::var_os("HOME") {
        folders.push(Path::new(&home).join(".local/share/hunspell"));
    }
    folders
}

pub(crate) fn language_of(stem: &str) -> Option<&str> {
    let code = stem.split(['_', '-']).next()?;
    let letters = (2..=3).contains(&code.len()) && code.chars().all(|c| c.is_ascii_lowercase());
    letters.then_some(code)
}

fn stems() -> Vec<(String, PathBuf)> {
    let mut found: Vec<(String, PathBuf)> = Vec::new();
    for folder in folders() {
        let Ok(entries) = fs::read_dir(&folder) else {
            continue;
        };
        for path in entries.filter_map(|entry| entry.ok().map(|entry| entry.path())) {
            let stem = path.file_stem().and_then(|stem| stem.to_str());
            let is_dic = path.extension().is_some_and(|ext| ext == "dic");
            if let Some(stem) = stem.filter(|_| is_dic)
                && language_of(stem).is_some()
                && path.with_extension("aff").is_file()
                && !found.iter().any(|(name, _)| name == stem)
            {
                found.push((stem.to_owned(), path));
            }
        }
    }
    found
}

pub(crate) fn read(code: &str) -> Option<(String, String)> {
    let mut candidates: Vec<(String, PathBuf)> = stems()
        .into_iter()
        .filter(|(stem, _)| language_of(stem) == Some(code))
        .collect();
    let first = PREFERRED
        .iter()
        .find(|(language, _)| *language == code)
        .map(|(_, stem)| *stem);
    candidates.sort_by(|a, b| {
        (Some(a.0.as_str()) != first, &a.0).cmp(&(Some(b.0.as_str()) != first, &b.0))
    });
    candidates.into_iter().find_map(|(_, dic)| {
        let words = fs::read_to_string(&dic).ok()?;
        let rules = fs::read_to_string(dic.with_extension("aff")).ok()?;
        Some((rules, words))
    })
}

