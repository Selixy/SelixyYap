use std::{collections::BTreeMap, fs, fs::File, io::Write};

use selixyyap_plugins::{Capability, Kept, Offers, catalogue, file_name, find, import, switch};
use zip::{ZipWriter, write::FileOptions};

fn description(id: &str) -> String {
    format!(r#"{{"contract":1,"id":"{id}","name":"Mine","capabilities":["words"]}}"#)
}

#[test]
fn only_described_programs_are_listed_and_found_beside_their_file() {
    let root = tempfile::tempdir().unwrap();
    assert!(catalogue(root.path()).is_empty());
    let folder = root.path().join("plugins");
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("mine.plugin.json"), description("my-words")).unwrap();
    fs::write(folder.join("bad.plugin.json"), description("../out")).unwrap();
    let listed = catalogue(root.path());
    let ids: Vec<&str> = listed.iter().map(|plugin| &*plugin.id).collect();
    assert_eq!(ids, ["my-words"]);
    assert_eq!(find(&listed[0]), None);
    fs::write(folder.join(file_name("mine")), "").unwrap();
    assert_eq!(find(&listed[0]), Some(folder.join(file_name("mine"))));
}

#[test]
fn a_zip_with_a_description_and_its_program_is_imported() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("mine.zip");
    let mut zip = ZipWriter::new(File::create(&path).unwrap());
    zip.start_file("mine.plugin.json", FileOptions::default())
        .unwrap();
    zip.write_all(description("my-words").as_bytes()).unwrap();
    zip.start_file(file_name("mine"), FileOptions::default())
        .unwrap();
    zip.finish().unwrap();
    let (id, binary) = import(&path, root.path()).unwrap();
    assert_eq!(&*id, "my-words");
    assert!(binary.is_file());
    assert_eq!(catalogue(root.path()).len(), 1);
}

#[test]
fn switching_one_words_plugin_on_switches_the_other_off() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("plugins");
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("one.plugin.json"), description("one")).unwrap();
    fs::write(folder.join("two.plugin.json"), description("two")).unwrap();
    let listed = catalogue(root.path());
    let mut kept = listed
        .iter()
        .map(|plugin| (plugin.id.to_string(), Kept::default()))
        .collect();
    switch(&mut kept, &listed, &listed[0], true);
    switch(&mut kept, &listed, &listed[1], true);
    assert!(!kept["one"].active);
    assert!(kept["two"].active);
}

#[test]
fn only_an_active_described_program_offers_its_capabilities() {
    let folder = tempfile::tempdir().unwrap();
    let binary = folder.path().join(file_name("mine"));
    fs::write(&binary, "").unwrap();
    let mut kept = BTreeMap::from([(
        "my-words".to_owned(),
        Kept {
            binary: Some(binary),
            active: true,
        },
    )]);
    assert_eq!(Offers::read(&kept), Offers::default(), "no description");
    fs::write(
        folder.path().join("mine.plugin.json"),
        description("my-words"),
    )
    .unwrap();
    let offers = Offers::read(&kept);
    assert!(offers.of(Capability::Words).is_some());
    assert!(offers.of(Capability::Learn).is_none());
    kept.values_mut().for_each(|plugin| plugin.active = false);
    assert_eq!(Offers::read(&kept), Offers::default());
}
