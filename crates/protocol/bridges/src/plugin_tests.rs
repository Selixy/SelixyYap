use super::{linked, migrate, plugin, trusted};
use selixyyap_model::network::Network;

fn layout(root: &std::path::Path, text: &str) {
    std::fs::write(root.join("layout.json"), text).unwrap();
}

#[test]
fn each_messenger_has_its_plugin_and_program() {
    assert_eq!(plugin::id(Network::WhatsApp), Some("selixy-whatsapp"));
    assert_eq!(plugin::program(Network::LinkedIn), Some("selixyyap-linkedin"));
    assert_eq!(plugin::id(Network::Discord), None);
    assert_eq!(plugin::network_of("selixy-messenger"), Some(Network::Messenger));
    assert_eq!(plugin::network_of("selixy-fast-write"), None);
    assert_eq!(plugin::folder(Network::Instagram), Some("ig"));
}

#[test]
fn a_plugin_is_on_only_when_layout_says_so() {
    let dir = tempfile::tempdir().unwrap();
    assert!(!plugin::active(dir.path(), Network::WhatsApp));
    layout(dir.path(), r#"{"plugins":{"selixy-whatsapp":{"active":false}}}"#);
    assert!(!plugin::active(dir.path(), Network::WhatsApp));
    layout(dir.path(), r#"{"plugins":{"selixy-whatsapp":{"active":true}}}"#);
    assert!(plugin::active(dir.path(), Network::WhatsApp));
    assert!(!plugin::active(dir.path(), Network::Messenger));
}

#[test]
fn the_old_data_folder_moves_into_each_plugin_once() {
    let root = tempfile::tempdir().unwrap();
    let old = root.path().join("bridges");
    std::fs::create_dir_all(old.join("wa")).unwrap();
    std::fs::write(old.join("wa").join("session.db"), b"session").unwrap();
    std::fs::create_dir_all(old.join("ms")).unwrap();
    std::fs::write(old.join("linked.json"), r#"["wa","ms"]"#).unwrap();
    std::fs::write(old.join("trusted.json"), r#"["wa:1:2","ms:3:4"]"#).unwrap();

    migrate::run(root.path());
    migrate::run(root.path());

    assert_eq!(
        std::fs::read(root.path().join("plugins/selixy-whatsapp/wa/session.db")).unwrap(),
        b"session"
    );
    assert!(root.path().join("plugins/selixy-messenger/ms").is_dir());
    assert!(!old.join("wa").exists());
    assert!(!old.join("linked.json").exists());
    assert!(!old.join("trusted.json").exists());
    let expected = [Network::WhatsApp, Network::Messenger].into_iter().collect();
    assert_eq!(linked::load(root.path()), expected);
    let trusted = trusted::load(root.path());
    assert!(trusted.contains("wa:1:2") && trusted.contains("ms:3:4"));
}
