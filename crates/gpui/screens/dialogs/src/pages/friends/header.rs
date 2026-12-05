// L'en-tête de la page Amis : titre, onglets et bouton de nouveau message privé.

use gpui::{Context, ElementId, ParentElement, Styled, div, px};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_dialogs::blocked_people;
use selixyyap_gpui_kit::{
    ButtonSize, Glyph, HeaderBar, Icon, IconButton, Tab as Pill, color, metrics, theme,
};

use super::{Friends, Tab};
use crate::common::send_on_click;

fn pill(
    (index, label, shown): (usize, &'static str, Tab),
    friends: &Friends,
    cx: &Context<'_, Friends>,
) -> Pill {
    let pill = Pill::new(ElementId::from(("friends-tab", index)), label)
        .selected(shown == friends.tab)
        .on_click(cx.listener(move |friends, _, _, cx| friends.show(shown, cx)));
    match shown {
        Tab::Add => pill.call(),
        _ => pill,
    }
}

pub(super) fn header(friends: &Friends, cx: &Context<'_, Friends>) -> HeaderBar {
    let state = friends.session.read(cx).state();
    let mut tabs = vec![
        (0, tr("common.online"), Tab::Online),
        (1, tr("contacts.header.all"), Tab::All),
        (2, tr("contacts.header.pending"), Tab::Pending),
    ];
    if !blocked_people(state, "").is_empty() {
        tabs.push((3, tr("contacts.header.blocked"), Tab::Blocked));
    }
    tabs.push((4, tr("common.add"), Tab::Add));
    let bar = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(metrics::SPACE_MD))
        .children(tabs.into_iter().map(|shown| pill(shown, friends, cx)));
    let new = IconButton::new("friends-new-dm", Icon::MessageCirclePlus)
        .size(ButtonSize::Sm)
        .plain()
        .tooltip(tr("contacts.header.new_group_dm"))
        .on_click(send_on_click(&friends.session, || Action::OpenNewDm));
    let icon = div()
        .flex_none()
        .w(px(metrics::BUTTON_SM - metrics::SPACE_XS))
        .pl(px((metrics::BUTTON_SM - metrics::ICON_MEDIUM) / 2.))
        .child(
            Glyph::new(Icon::Friends)
                .size(metrics::ICON_MEDIUM)
                .color(color(theme(cx).muted)),
        );
    HeaderBar::new()
        .leading(icon)
        .title(tr("profile.look.friends"))
        .controls(bar)
        .tool(new)
}
