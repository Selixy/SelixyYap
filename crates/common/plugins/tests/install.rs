use std::{fs::File, io::Write, path::Path};

use selixyyap_plugins::{ImportError, Kept, Status, file_name, import, status};
use zip::{ZipWriter, write::FileOptions};

fn archive(at: &Path, entries: &[&str]) {
    let mut zip = ZipWriter::new(File::create(at).unwrap());
    for name in entries {
        zip.start_file(*name, FileOptions::default()).unwrap();
        let content: &[u8] = if name.ends_with(".plugin.json") {
            br#"{"contract":1,"id":"mine","name":"Mine","capabilities":["words"]}"#
        } else {
            b"content"
        };
        zip.write_all(content).unwrap();
    }
    zip.finish().unwrap();
}

#[test]
fn a_zip_gives_the_whole_folder_of_a_described_program() {
    let root = tempfile::tempdir().unwrap();
    let zip = root.path().join("plugin.zip");
    let program = format!("release/{}", file_name("mine"));
    archive(
        &zip,
        &[
            program.as_str(),
            "release/mine.plugin.json",
            "release/lang/fr/LC_MESSAGES/words.po",
            "elsewhere.txt",
        ],
    );
    let (id, binary) = import(&zip, root.path()).unwrap();
    let folder = root.path().join("plugins").join(&*id);
    assert_eq!(binary, folder.join(file_name("mine")));
    assert!(binary.is_file());
    assert!(folder.join("lang/fr/LC_MESSAGES/words.po").is_file());
    assert!(!folder.join("elsewhere.txt").exists());
}

#[test]
fn a_file_that_holds_no_described_plugin_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let zip = root.path().join("other.zip");
    archive(&zip, &["program"]);
    assert!(matches!(
        import(&zip, root.path()),
        Err(ImportError::Unknown)
    ));
    std::fs::write(&zip, "not a zip").unwrap();
    assert!(matches!(
        import(&zip, root.path()),
        Err(ImportError::NotZip)
    ));
    assert!(!root.path().join("plugins").exists());
}

#[test]
fn the_status_follows_what_is_kept_and_on_disk() {
    let root = tempfile::tempdir().unwrap();
    let binary = root.path().join("program");
    let mut kept = Kept {
        binary: Some(binary.clone()),
        active: true,
    };
    assert_eq!(status(None), Status::NotAdded);
    assert_eq!(status(Some(&kept)), Status::Missing);
    std::fs::write(&binary, "").unwrap();
    assert_eq!(status(Some(&kept)), Status::Active);
    kept.active = false;
    assert_eq!(status(Some(&kept)), Status::Added);
}
