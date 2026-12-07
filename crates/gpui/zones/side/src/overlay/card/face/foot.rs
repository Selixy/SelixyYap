use gpui::{
    AnyElement, App, ClickEvent, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px, white,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, Icon, color, metrics, theme};

use super::card::Press;

const FIELD_HEIGHT: f32 = 44.;

pub enum Foot {
    Account(AnyElement),
    Edit(Press),
    Message(Press),
    Idle,
}

pub(super) fn foot_element(foot: Foot, name: &str, large: bool, cx: &App) -> AnyElement {
    match foot {
        Foot::Account(menus) => menus,
        Foot::Edit(press) => {
            edit_button(move |event, window, cx| press(event, window, cx)).into_any_element()
        }
        Foot::Message(press) if large => send_button(press).into_any_element(),
        Foot::Message(press) => message_field(
            name,
            move |event, window, cx| press(event, window, cx),
            cx,
        )
        .into_any_element(),
        Foot::Idle => Button::new("person-idle", tr("profile.face.send_message"))
            .kind(ButtonKind::Secondary)
            .icon(Icon::MessageCircle)
            .disabled(true)
            .into_any_element(),
    }
}

fn send_button(press: Press) -> impl IntoElement {
    let button = Button::new("person-send", tr("profile.face.send_message"))
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Sm)
        .icon(Icon::MessageCircle)
        .on_click(move |event, window, cx| press(event, window, cx));
    div().flex().child(button)
}

fn message_field(
    name: &str,
    open: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let theme = theme(cx);
    let hint: SharedString = tr("profile.face.message_user").replace("{}", name).into();
    div()
        .id("person-message")
        .flex()
        .items_center()
        .h(px(FIELD_HEIGHT))
        .px(px(metrics::SPACE_MD))
        .rounded(px(metrics::RADIUS_SM))
        .bg(white().opacity(metrics::PROFILE_FIELD_WASH))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .text_color(color(theme.muted))
        .cursor_text()
        .on_click(open)
        .child(hint)
}

fn edit_button(edit: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> impl IntoElement {
    Button::new("person-edit-profile", tr("common.edit_profile"))
        .kind(ButtonKind::Secondary)
        .icon(Icon::Pencil)
        .on_click(edit)
        .w_full()
}
