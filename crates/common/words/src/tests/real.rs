use std::path::PathBuf;

use selixyyap_plugins::{Capability, Offers};

use super::support::offers;
use crate::Plugins;

#[test]
#[ignore = "needs SELIXY_FAST_WRITE_BIN"]
fn the_real_program_starts_proposes_learns_and_stops() {
    let binary = std::env::var_os("SELIXY_FAST_WRITE_BIN").expect("the binary");
    let folder = tempfile::tempdir().expect("a folder");
    let copy = folder.path().join("program");
    std::fs::copy(PathBuf::from(binary), &copy).expect("a copy");
    let mut plugins = Plugins::new(folder.path());
    plugins.offer(offers("real", &copy, r#"["words","learn"]"#));
    let words = plugins.answering(Capability::Words).expect("started");
    let languages = ["fr".to_owned()];
    words.learn("le Selixy aime le Selixy");
    let found = words.suggest("Sel", 3, &languages, None).expect("words");
    assert_eq!(found.range, 0..3);
    assert!(found.words.iter().any(|word| word == "Selixy"), "{found:?}");
    plugins.offer(Offers::default());
    assert!(!plugins.running());
}
