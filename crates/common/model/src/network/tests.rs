use super::{
    Messenger, Network, messengers, register,
    stand_ins::{IG, LI, MS, WA},
};
use crate::discord_ids;

#[test]
fn room_ids_name_their_network() {
    let ids = [
        discord_ids::room_id("10", "11"),
        discord_ids::room_id(discord_ids::DM_GUILD, "20"),
        discord_ids::server_id("10"),
        String::new(),
        "!wa:example.org".to_owned(),
    ];
    for id in ids {
        assert_eq!(Network::of(&id), Network::Discord);
    }
}

#[test]
fn messenger_ids_name_their_messenger() {
    assert_eq!(Network::of("wa:acc:chat"), WA);
    assert_eq!(Network::of("ms:acc:chat"), MS);
    assert_eq!(Network::of("ig:acc:chat"), IG);
    assert_eq!(Network::from_prefix("li:"), Some(LI));
    assert_eq!(Network::from_prefix("fk"), None);
    assert!(IG.is_bridged() && !Network::Discord.is_bridged());
}

#[test]
fn a_saved_messenger_waits_for_its_plugin() {
    let saved: Network = serde_json::from_str("\"Later\"").unwrap();
    assert!(!messengers().contains(&saved));
    assert_eq!(serde_json::to_string(&saved).unwrap(), "\"Later\"");
    let added = register(Messenger {
        plugin: "later".to_owned(),
        prefix: "lt".to_owned(),
        label: "Later".to_owned(),
        ..Messenger::default()
    });
    assert_eq!(added, Some(saved));
    assert_eq!(Network::of("lt:acc:chat"), saved);
    assert!(messengers().contains(&saved));
}
