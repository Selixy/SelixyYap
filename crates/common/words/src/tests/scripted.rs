#![cfg(unix)]

use std::fs;

use selixyyap_plugins::{Capability, Offers};

use super::support::{offers, script};
use crate::Plugins;

const CONTRACT: &str = r#"
n=0
while read -r line; do
  n=$((n + 1))
  printf '%s\n' "$line" >> "$2/received"
  printf '{"id":%s,"ok":true,"protocol":1,"capabilities":["words","learn"],' "$n"
  printf '"range":[0,2],"words":["hello"]}\n'
done
: > "$2/stopped"
"#;

const OLDER: &str = r#"
n=0
while read -r line; do
  n=$((n + 1))
  case "$line" in
    *'"op":"hello"'*) printf '{"id":%s,"ok":true,"protocol":1}\n' "$n" ;;
    *'"op":"suggest"'*) printf '{"id":%s,"ok":true,"range":[0,2],"words":["help"]}\n' "$n" ;;
    *) printf '{"id":null,"ok":false,"error":"unknown"}\n' ;;
  esac
done
"#;

const SLOW: &str = r#"
while read -r line; do
  printf '%s\n' "$line" >> "$2/received"
  case "$line" in
    *'"op":"hello"'*) printf '{"id":1,"ok":true,"protocol":1}\n' ;;
  esac
done
"#;

fn suggest(plugins: &mut Plugins) -> Option<Vec<String>> {
    let words = plugins.answering(Capability::Words)?;
    Some(words.suggest("he", 2, &[], None)?.words)
}

#[test]
fn a_plugin_is_sent_only_what_its_capabilities_ask_for_and_stops_when_withdrawn() {
    for (declared, sent, held) in [
        (r#"["words"]"#, "suggest", "learn"),
        (r#"["learn"]"#, "learn", "suggest"),
    ] {
        let root = tempfile::tempdir().expect("a folder");
        let program = script(root.path(), CONTRACT);
        let mut plugins = Plugins::new(root.path());
        plugins.offer(offers("fake", &program, declared));
        assert!(!plugins.running(), "nothing starts before it is needed");
        let words = suggest(&mut plugins);
        assert_eq!(words.is_some(), sent == "suggest");
        if let Some(learner) = plugins.answering(Capability::Learn) {
            learner.learn("a message");
        }
        plugins.offer(Offers::default());
        assert!(!plugins.running());
        let data = root.path().join("plugins/fake");
        assert!(data.join("stopped").is_file());
        let received = fs::read_to_string(data.join("received")).expect("lines");
        assert!(received.contains(&format!(r#""op":"{sent}""#)));
        assert!(!received.contains(&format!(r#""op":"{held}""#)));
    }
}

#[test]
fn a_program_that_names_no_capability_when_greeting_still_completes() {
    let root = tempfile::tempdir().expect("a folder");
    let program = script(root.path(), OLDER);
    let mut plugins = Plugins::new(root.path());
    plugins.offer(offers("fake", &program, r#"["words"]"#));
    assert_eq!(suggest(&mut plugins), Some(vec!["help".to_owned()]));
}

#[test]
fn a_request_left_unanswered_is_cancelled() {
    let root = tempfile::tempdir().expect("a folder");
    let program = script(root.path(), SLOW);
    let mut plugins = Plugins::new(root.path());
    plugins.offer(offers("fake", &program, r#"["words"]"#));
    assert_eq!(suggest(&mut plugins), None);
    plugins.offer(Offers::default());
    let received = fs::read_to_string(root.path().join("plugins/fake/received")).expect("lines");
    assert!(received.contains(r#""op":"cancel""#) && received.contains(r#""request":2"#));
}

#[test]
fn without_an_offer_nothing_runs() {
    let root = tempfile::tempdir().expect("a folder");
    let mut plugins = Plugins::new(root.path());
    assert_eq!(suggest(&mut plugins), None);
    assert!(plugins.answering(Capability::Learn).is_none());
    assert!(!plugins.running());
    assert!(!root.path().join("plugins").exists());
}
