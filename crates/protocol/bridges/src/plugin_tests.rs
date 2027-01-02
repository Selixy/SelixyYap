use std::path::Path;

use super::plugin;
use selixyyap_model::network::{self, Network};

const DESCRIPTION: &str = r#"{
    "contract": 1,
    "id": "plugin-tt",
    "name": "Tested",
    "capabilities": ["messenger"],
    "messenger": {"prefix": "tt", "logo": "logo.svg", "archives": true}
}"#;

fn install(root: &Path, active: bool) {
    let folder = root.join("plugins/plugin-tt");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("tested.plugin.json"), DESCRIPTION).unwrap();
    std::fs::write(folder.join("logo.svg"), "<svg/>").unwrap();
    let program = folder.join(format!("tested{}", std::env::consts::EXE_SUFFIX));
    std::fs::write(&program, "").unwrap();
    let layout = serde_json::json!({
        "plugins": {"plugin-tt": {"active": active, "binary": program}},
    });
    std::fs::write(root.join("layout.json"), layout.to_string()).unwrap();
}

#[test]
fn a_described_plugin_brings_its_messenger() {
    let root = tempfile::tempdir().unwrap();
    install(root.path(), true);
    plugin::register(root.path());
    let network = Network::of("tt:account:chat");
    let known = network.messenger().unwrap();
    assert_eq!(
        (network.label(), known.plugin.as_str()),
        ("Tested", "plugin-tt")
    );
    assert!(known.archives && !known.leaves_groups && known.logo.is_some());
    assert_eq!(network::of_plugin("plugin-tt"), Some(network));
    assert_eq!(plugin::folder(network), Some("tt"));
    assert_eq!(
        plugin::dir(root.path(), network),
        Some(root.path().join("plugins/plugin-tt"))
    );
    assert!(plugin::programs(root.path()).contains_key("plugin-tt"));
    install(root.path(), false);
    assert!(plugin::programs(root.path()).is_empty());
}

#[test]
fn without_a_plugin_no_program_runs() {
    let root = tempfile::tempdir().unwrap();
    assert!(plugin::programs(root.path()).is_empty());
}
