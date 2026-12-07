use gpui::{
    AnyElement, Div, Entity, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};
use selixyyap_chat::{ChatContext, people::Avatar};
use selixyyap_core::{
    application::{Action, RoleInput},
    chat::RoleMember,
    i18n::tr,
};
use selixyyap_gpui_kit::{Glyph, Icon, Tooltip, metrics};
use selixyyap_gpui_session::Session;

pub(crate) const HEIGHT: f32 = 44.0;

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

fn tag_line(member: &RoleMember, (text, muted): (Hsla, Hsla)) -> Div {
    let username = member.username.as_ref().map(|username| {
        div()
            .truncate()
            .font_weight(FontWeight::NORMAL)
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
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .child(
            div()
                .truncate()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(text)
                .child(member.name.clone()),
        )
        .children(username)
}

pub(super) fn member_row(
    (session, chat): (&Entity<Session>, &ChatContext),
    (index, member): (usize, &RoleMember),
    removable: bool,
    (inks, hover): ((Hsla, Hsla), Hsla),
) -> AnyElement {
    let url = Some(member.avatar.as_str()).filter(|url| !url.is_empty());
    let avatar = Avatar::new(
        ("role-member-avatar", index),
        SharedString::from(member.name.clone()),
        chat.clone(),
    )
    .size(metrics::ROLE_MEMBER_AVATAR)
    .picture(url);
    let words = if removable {
        tr("common.remove_member")
    } else {
        tr("server_settings.members.members_cannot_be_manually_added_or_remo")
    };
    let id = member.id.clone();
    let session = session.clone();
    let remove = div()
        .id(("role-member-remove", index))
        .flex_none()
        .tooltip(Tooltip::text(words))
        .when(!removable, |remove| remove.opacity(metrics::DISABLED_OPACITY))
        .when(removable, |remove| {
            remove
                .cursor_pointer()
                .on_click(move |_, _, cx| {
                    let input = RoleInput::RemoveMember(id.clone());
                    session.update(cx, |session, cx| {
                        session.dispatch(Action::Roles(input), cx);
                    });
                })
        })
        .child(
            Glyph::new(Icon::CircleX)
                .size(metrics::ICON_SMALL)
                .color(inks.1),
        );
    div()
        .id(("role-member", index))
        .flex()
        .w_full()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .h(px(metrics::ROLE_MEMBER_ROW_HEIGHT))
        .px(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_XS))
        .hover(move |style| style.bg(hover))
        .child(avatar)
        .child(tag_line(member, inks))
        .child(remove)
        .into_any_element()
}
