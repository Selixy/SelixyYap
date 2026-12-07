use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use selixyyap_core::{
    application::Action,
    i18n::{tr, trn},
};
use selixyyap_gpui_kit::{Glyph, Icon, metrics, nav_active_color};

use crate::common::{
    DELAY_SELECT_WIDTH, EXPANDER_SIDE, Pick, Ui, note, page_section, select, setting_label, stack,
};

const MINUTES: u64 = 10;

fn expander(ui: Ui<'_>) -> AnyElement {
    let open = ui.screen.advanced_notices;
    let (title, icon) = if open {
        (
            "settings.notifications.hide_advanced_notification_settings",
            Icon::ChevronUp,
        )
    } else {
        (
            "settings.notifications.show_advanced_notification_settings",
            Icon::ChevronDown,
        )
    };
    let words = stack()
        .gap(px(metrics::SPACE_XXS))
        .child(setting_label(ui, tr(title)))
        .children(
            (!open).then(|| note(ui, tr("settings.notifications.mobile_notification_delay"))),
        );
    let button = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(EXPANDER_SIDE))
        .rounded(px(metrics::RADIUS_SM))
        .bg(nav_active_color(ui.cx))
        .child(
            Glyph::new(icon)
                .size(metrics::ICON)
                .color(ui.ink(|theme| theme.text)),
        );
    div()
        .id("advanced-notices")
        .flex()
        .pt(px(metrics::SPACE_SM))
        .items_center()
        .justify_between()
        .cursor_pointer()
        .child(words)
        .child(button)
        .on_click(
            ui.handle
                .act(|screen, _, _| screen.advanced_notices = !screen.advanced_notices),
        )
        .into_any_element()
}

fn delay(ui: Ui<'_>) -> AnyElement {
    let current = ui.handle.session().read(ui.cx).state().discord_afk_timeout;
    let picks = (1..=MINUTES)
        .map(|minutes| {
            let send = ui.handle.send(move || Action::AfkTimeout(minutes * 60));
            Pick::new(trn("{n} minute", "{n} minutes", minutes as usize), send)
                .chosen(current == minutes * 60)
        })
        .collect();
    let words = stack()
        .flex_1()
        .min_w_0()
        .gap(px(metrics::SPACE_XXS))
        .child(setting_label(
            ui,
            tr("settings.notifications.mobile_notification_delay"),
        ))
        .child(note(ui, tr("settings.notifications.mobile_delay_about")));
    div()
        .flex()
        .items_start()
        .gap(px(metrics::SPACE_LG))
        .pt(px(metrics::SPACE_MD + metrics::SPACE_SM))
        .child(words)
        .child(div().flex_none().w(px(DELAY_SELECT_WIDTH)).child(select(
            ui,
            "mobile-delay",
            trn("{n} minute", "{n} minutes", (current / 60) as usize),
            picks,
        )))
        .into_any_element()
}

pub(in crate::pages::general::notifications) fn advanced_section(ui: Ui<'_>) -> AnyElement {
    let mut rows = vec![expander(ui)];
    if ui.screen.advanced_notices {
        rows.push(delay(ui));
    }
    page_section(ui, tr("settings.notifications.advanced"), rows)
}
