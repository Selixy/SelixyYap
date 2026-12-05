use gpui::SharedString;
use selixyyap_core::{
    chat::{ChatMember, Role},
    i18n::tr,
};
use selixyyap_gpui_kit::sentence_case;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Line {
    Heading(SharedString),
    Member(usize),
}

fn heading(
    members: &[ChatMember],
    before: Option<&ChatMember>,
    member: &ChatMember,
) -> Option<SharedString> {
    if let Some(group) = &member.group {
        let opens = before.is_none_or(|before| before.group.as_ref() != Some(group));
        return opens.then(|| translated(group));
    }
    if before.is_some_and(|before| before.role == member.role) {
        return None;
    }
    let count = members
        .iter()
        .filter(|other| other.role == member.role)
        .count();
    let role = match member.role {
        Role::Admin => tr("common.admins"),
        Role::Moderator => tr("looks.moderators"),
        Role::Member => tr("common.members"),
    };
    let role = sentence_case(role);
    Some(format!("{role} — {count}").into())
}

fn translated(group: &str) -> SharedString {
    let (name, count) = group.split_once(" — ").unwrap_or((group, ""));
    let name = match name {
        "Online" => tr("common.online"),
        "Offline" => tr("status.offline"),
        _ => return group.to_owned().into(),
    };
    match count {
        "" => name.into(),
        count => format!("{name} — {count}").into(),
    }
}

pub(super) fn lines(members: &[ChatMember]) -> Vec<Line> {
    let mut lines = Vec::with_capacity(members.len());
    let mut before = None;
    for (index, member) in members.iter().enumerate() {
        lines.extend(heading(members, before, member).map(Line::Heading));
        lines.push(Line::Member(index));
        before = Some(member);
    }
    lines
}
