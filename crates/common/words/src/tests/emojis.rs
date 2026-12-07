#![cfg(unix)]

use super::support::{offers, script};
use crate::plugin_emojis;

const SOURCE: &str = r#"
n=0
while read -r line; do
  n=$((n + 1))
  printf '{"id":%s,"ok":true,"protocol":1,"emojis":[' "$n"
  printf '{"code":":kappa:","file":"kappa.png"},{"code":":out:","file":"../out.png"},'
  printf '{"code":":abs:","file":"/etc/hostname"}]}\n'
done
"#;

#[test]
fn a_plugin_lists_emoji_that_stay_in_its_folder() {
    let root = tempfile::tempdir().expect("a folder");
    let program = script(root.path(), SOURCE);
    let found = plugin_emojis(root.path(), &offers("fake", &program, r#"["emojis"]"#));
    let file = root.path().join("plugins/fake/kappa.png");
    assert_eq!(found, [(":kappa:".to_owned(), file)]);
}

#[test]
fn a_plugin_without_the_capability_is_not_started() {
    let root = tempfile::tempdir().expect("a folder");
    let program = script(root.path(), SOURCE);
    let found = plugin_emojis(root.path(), &offers("fake", &program, r#"["words"]"#));
    assert!(found.is_empty());
    assert!(!root.path().join("plugins/fake").exists());
}
