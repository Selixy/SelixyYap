use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::RwLock,
};

static FOLDERS: RwLock<Vec<PathBuf>> = RwLock::new(Vec::new());

static TEXTS: RwLock<Option<HashMap<String, HashMap<String, &'static str>>>> = RwLock::new(None);

pub fn load<'a>(root: &Path, active: impl IntoIterator<Item = &'a str>) {
    let folders = active
        .into_iter()
        .map(|id| root.join("plugins").join(id).join("lang"))
        .collect();
    *FOLDERS.write().unwrap_or_else(|error| error.into_inner()) = folders;
    reload();
}

pub fn reload() {
    let folders = FOLDERS.read().unwrap_or_else(|error| error.into_inner());
    let mut by_code: HashMap<String, HashMap<String, &'static str>> = HashMap::new();
    for folder in folders.iter() {
        read_plugin(folder, &mut by_code);
    }
    let mut slot = TEXTS.write().unwrap_or_else(|error| error.into_inner());
    *slot = Some(by_code);
}

fn read_plugin(translations: &Path, by_code: &mut HashMap<String, HashMap<String, &'static str>>) {
    let Ok(languages) = std::fs::read_dir(translations) else {
        return;
    };
    for language in languages.flatten() {
        let code = language.file_name().to_string_lossy().into_owned();
        let Ok(files) = std::fs::read_dir(language.path().join("LC_MESSAGES")) else {
            continue;
        };
        for file in files.flatten() {
            let path = file.path();
            if path.extension().is_none_or(|extension| extension != "po") {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let texts = by_code.entry(code.clone()).or_default();
            for (id, forms) in crate::i18n::parse_po(&text) {
                if let Some(first) = forms.into_iter().next().filter(|first| !first.is_empty()) {
                    texts.insert(id, Box::leak(first.into_boxed_str()));
                }
            }
        }
    }
}

pub fn text(code: &str, id: &str) -> Option<&'static str> {
    let slot = TEXTS.read().unwrap_or_else(|error| error.into_inner());
    slot.as_ref()?.get(code)?.get(id).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plugin_text_reads_in_its_language_and_is_found_by_its_identifier() {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("plugins/test/lang/fr/LC_MESSAGES");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(
            folder.join("test.po"),
            "msgid \"\"\nmsgstr \"\"\n\nmsgid \"test.hello\"\nmsgstr \"Bonjour\"\n",
        )
        .unwrap();
        load(root.path(), []);
        assert_eq!(text("fr", "test.hello"), None);
        load(root.path(), ["test"]);
        assert_eq!(text("fr", "test.hello"), Some("Bonjour"));
        assert_eq!(text("de", "test.hello"), None);
    }
}
