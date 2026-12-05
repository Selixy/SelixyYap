use gpui::{
    AnyElement, Div, Entity, FontWeight, Hsla, IntoElement, ParentElement, SharedString, Styled,
    div, px,
};
use selixyyap_chat::{ChatContext, people::Avatar};
use selixyyap_core::{
    application::{Action, RoleInput},
    chat::RoleMember,
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, metrics};
use selixyyap_gpui_session::Session;

pub(crate) const HEIGHT: f32 = 44.0;
const AVATAR: f32 = 32.0;

pub(crate) fn names(member: &RoleMember, (text, muted): (Hsla, Hsla)) -> Div {
    let username = member.username.as_ref().map(|username| {
        div()
            .truncate()
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .text_color(muted)
            .child(username.clone())
    });
    div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .overflow_hidden()
        .child(
            div()
                .truncate()
                .text_size(px(metrics::TEXT_SIZE))
                .font_weight(FontWeight::MEDIUM)
                .text_color(text)
                .child(member.name.clone()),
        )
        .children(username)
}

pub(super) fn member_row(
    (session, chat): (&Entity<Session>, &ChatContext),
    (index, member): (usize, &RoleMember),
    removable: bool,
    inks: (Hsla, Hsla),
) -> AnyElement {
    let url = Some(member.avatar.as_str()).filter(|url| !url.is_empty());
    let avatar = Avatar::new(
        ("role-member-avatar", index),
        SharedString::from(member.name.clone()),
        chat.clone(),
    )
    .size(AVATAR)
    .picture(url);
    let words = if removable {
        tr("common.remove_member")
    } else {
        tr("server_settings.members.members_cannot_be_manually_added_or_remo")
    };
    let id = member.id.clone();
    let session = session.clone();
    let remove = IconButton::new(("role-member-remove", index), Icon::X)
        .size(ButtonSize::Sm)
        .tooltip(words)
        .disabled(!removable)
        .on_click(move |_, _, cx| {
            let input = RoleInput::RemoveMember(id.clone());
            session.update(cx, |session, cx| {
                session.dispatch(Action::Roles(input), cx);
            });
        });
    div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .h(px(HEIGHT))
        .pr(px(metrics::SPACE_XXS))
        .child(avatar)
        .child(names(member, inks))
        .child(remove)
        .into_any_element()
}
