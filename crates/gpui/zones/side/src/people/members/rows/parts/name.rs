use gpui::SharedString;
use selixyyap_chat::people::{Author, BadgeKind, Name};
use selixyyap_core::{chat::ChatMember, clock, i18n, i18n::tr};

use super::member_group;
use crate::people::members::rows::RowLook;

fn badges(look: &RowLook, member: &ChatMember) -> impl Iterator<Item = BadgeKind> {
    let icon = member.role_icon.as_deref();
    let boosting = member.boosting_since.map(|since| {
        let day = clock::day(since / 1000);
        let text = i18n::fill(tr("looks.server_boosting_since"), &[&day]);
        BadgeKind::Boosting(text.into())
    });
    let timed_out = member.timed_out_until.is_some_and(|until| until > look.now);
    [
        icon.map(|icon| BadgeKind::RoleIcon(icon.to_owned().into())),
        look.cosmetics
            .tag(member.tag.as_ref())
            .cloned()
            .map(BadgeKind::Tag),
        member.bot.then(|| BadgeKind::app(member.verified_app)),
        boosting,
        timed_out.then_some(BadgeKind::TimedOut),
    ]
    .into_iter()
    .flatten()
}

pub fn name(look: &RowLook, member: &ChatMember) -> Author {
    let id = SharedString::from(format!("member-name-{}", member.id));
    let style = look.cosmetics.style(member.style.as_deref()).copied();
    let name = Name::new(id, member.name.clone(), look.chat.clone())
        .color(member.color)
        .base(look.colors.secondary.rgb_part())
        .style(style)
        .hover_group(member_group(member));
    badges(look, member).fold(Author::new(name, look.chat.clone()), Author::badge)
}
