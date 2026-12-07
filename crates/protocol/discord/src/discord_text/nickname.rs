use selixyyap_model::chat::RoleMember;

pub(super) fn under_nick(mut member: RoleMember, nick: Option<String>) -> RoleMember {
    let Some(nick) = nick else {
        return member;
    };
    let username = member
        .username
        .take()
        .unwrap_or_else(|| member.name.clone());
    member.username = (nick != username).then_some(username);
    member.name = nick;
    member
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_server_nickname_replaces_the_name_and_keeps_the_username() {
        let member = RoleMember {
            id: "1".into(),
            name: "selixy".into(),
            username: None,
            avatar: String::new(),
        };
        let shown = under_nick(member.clone(), Some("Sorën".into()));
        assert_eq!(shown.name, "Sorën");
        assert_eq!(shown.username.as_deref(), Some("selixy"));
        assert_eq!(under_nick(member.clone(), None), member);
    }
}
