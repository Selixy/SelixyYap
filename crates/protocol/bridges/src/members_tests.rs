use std::collections::HashMap;

use super::{members::chat_members, wire::Member};

fn member(id: &str, name: &str, admin: &str) -> Member {
    Member {
        id: id.into(),
        name: name.into(),
        avatar: String::new(),
        handle: format!("+{id}"),
        admin: admin.into(),
    }
}

#[test]
fn the_creator_and_admins_come_first_under_their_headings() {
    let wires = [
        member("3", "Zoe", ""),
        member("2", "Bob", "admin"),
        member("1", "Alice", "creator"),
        member("4", "", ""),
    ];
    let members = chat_members(&wires, &HashMap::new());
    let order: Vec<_> = members.iter().map(|member| member.id.as_str()).collect();
    assert_eq!(order, ["1", "2", "4", "3"]);
    assert_eq!(members[3].name, "Zoe");
    assert_eq!(members[2].name, "+4", "no name: the number");
    assert_eq!(members[0].group.as_deref(), Some("CREATOR — 1"));
    assert_eq!(members[1].group.as_deref(), Some("ADMINS — 1"));
    assert_eq!(members[2].group.as_deref(), Some("MEMBERS — 2"));
    assert!(members[1].presence.is_none(), "no presence invented");
}
