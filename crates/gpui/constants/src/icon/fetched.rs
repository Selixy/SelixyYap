use std::{
    cell::RefCell,
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Arc,
};

use gpui::{App, Global};

const EXTENSIONS: [&str; 2] = ["svg", "png"];

type Names = HashMap<String, Option<Arc<Path>>>;

#[derive(Default)]
struct Fetched {
    folder: PathBuf,
    found: RefCell<HashMap<&'static str, Names>>,
}

impl Global for Fetched {}

pub fn set_fetched(cx: &mut App, folder: PathBuf) {
    cx.set_global(Fetched {
        folder,
        found: RefCell::default(),
    });
}

pub fn fetched_file(cx: &App, group: &'static str, name: &str) -> Option<Arc<Path>> {
    let fetched = cx.try_global::<Fetched>()?;
    let mut known = fetched.found.borrow_mut();
    let names = known.entry(group).or_default();
    if let Some(found) = names.get(name) {
        return found.clone();
    }
    let found = find(&fetched.folder, group, name);
    names.insert(name.to_owned(), found.clone());
    found
}

fn find(folder: &Path, group: &str, name: &str) -> Option<Arc<Path>> {
    let plain = !name.is_empty()
        && name
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || "-_".contains(letter));
    if !plain || folder.as_os_str().is_empty() {
        return None;
    }
    let stem = folder.join(group).join(name);
    EXTENSIONS
        .iter()
        .map(|extension| stem.with_extension(extension))
        .find(|path| path.is_file())
        .map(Arc::from)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::find;

    #[test]
    fn only_a_plain_name_with_a_file_is_found() {
        let folder = std::env::temp_dir().join("selixyyap-fetched-names");
        fs::create_dir_all(folder.join("connections")).unwrap();
        fs::write(folder.join("connections/steam.png"), b"png").unwrap();

        fs::write(folder.join("discord.svg"), b"svg").unwrap();

        assert!(find(&folder, "", "discord").is_some());
        assert!(find(&folder, "connections", "steam").is_some());
        assert!(find(&folder, "connections", "twitch").is_none());
        assert!(find(&folder, "connections", "../connections/steam").is_none());

        fs::remove_dir_all(folder).unwrap();
    }
}
