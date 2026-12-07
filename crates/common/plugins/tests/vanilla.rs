use std::{fs, path::Path};

const NAMES: [&str; 7] = [
    "fastwrite",
    "fast-write",
    "fast_write",
    "selixy-whatsapp",
    "selixy-messenger",
    "selixy-instagram",
    "selixy-linkedin",
];

fn is_code(path: &Path) -> bool {
    let text = path.to_string_lossy();
    let tested = text.contains("/tests/") || text.ends_with("tests.rs");
    let source = path.extension().is_some_and(|found| found == "rs");
    source && !tested && !text.contains("/protocol/bridges/")
}

fn named(folder: &Path, found: &mut Vec<String>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            named(&path, found);
        } else if is_code(&path) {
            let text = fs::read_to_string(&path).unwrap().to_lowercase();
            if NAMES.iter().any(|name| text.contains(name)) {
                found.push(path.display().to_string());
            }
        }
    }
}

#[test]
fn the_code_knows_no_plugin_by_name() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let mut found = Vec::new();
    for folder in ["crates", "src"] {
        named(&root.join(folder), &mut found);
    }
    let template = fs::read_to_string(root.join("translations/selixyyap-ui.pot")).unwrap();
    assert!(
        !NAMES
            .iter()
            .any(|name| template.to_lowercase().contains(name))
    );
    assert_eq!(found, Vec::<String>::new());
}
