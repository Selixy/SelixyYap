use gpui::SharedString;
use selixyyap_chat::people::StatusLine;
use selixyyap_core::chat::ChatMember;

pub fn status(member: &ChatMember) -> Option<StatusLine> {
    let line = member.activity.as_deref();
    if StatusLine::blank(&member.activities, line, false) {
        return None;
    }
    Some(StatusLine::new(
        SharedString::from(format!("member-status-{}", member.id)),
        &member.activities,
        line.map(|line| SharedString::from(line.to_owned())),
    ))
}
