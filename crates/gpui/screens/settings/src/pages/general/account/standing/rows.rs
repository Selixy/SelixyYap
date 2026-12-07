use gpui::{
    AnyElement, Hsla, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_core::{
    i18n::tr,
    links::{AGE_RESTRICTED_HELP, GUIDELINES, TERMS},
};
use selixyyap_gpui_kit::{Glyph, Icon, badge_ground_color, metrics, positive_text_color};

use super::banner::age_banner;
use crate::common::{
    BADGE_SIDE, Ui, control_item, open_account, page_section, setting_label, web_links,
};

const ALL_GOOD: u32 = 100;

fn badge(icon: Icon, ink: Hsla, positive: bool) -> AnyElement {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(BADGE_SIDE))
        .rounded(px(metrics::RADIUS_SM))
        .bg(badge_ground_color(positive))
        .child(Glyph::new(icon).size(metrics::ICON).color(ink))
        .into_any_element()
}

fn age_row(ui: Ui<'_>) -> AnyElement {
    let about = web_links(
        ui,
        "age-restricted-help",
        tr("settings.account.adult_age_group_about").into(),
        (
            false,
            &[(
                tr("settings.account.age_restricted_content"),
                AGE_RESTRICTED_HELP,
            )],
        ),
    );
    control_item(
        ui,
        ("age-group", false),
        Some(badge(Icon::UserCircle, ui.ink(|theme| theme.text), false)),
        tr("settings.account.age_group"),
        vec![about.into_any_element()],
        setting_label(ui, tr("settings.account.adult")).into_any_element(),
    )
    .into_any_element()
}

fn standing_row(ui: Ui<'_>, good: bool) -> AnyElement {
    let about = web_links(
        ui,
        "account-standing-rules",
        tr("settings.account.account_standing_about").into(),
        (
            false,
            &[
                (tr("settings.account.terms_of_service"), TERMS),
                (tr("settings.account.community_guidelines"), GUIDELINES),
            ],
        ),
    );
    let trailing = div()
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_SM))
        .children(good.then(|| setting_label(ui, tr("settings.account.all_good"))))
        .child(
            Glyph::new(Icon::ChevronLargeRight)
                .size(metrics::ICON)
                .color(ui.ink(|theme| theme.secondary)),
        );
    let check = badge(Icon::CircleCheckFilled, positive_text_color(ui.cx), true);
    control_item(
        ui,
        ("account-standing", true),
        good.then_some(check),
        tr("settings.account.account_standing"),
        vec![about.into_any_element()],
        trailing.into_any_element(),
    )
    .on_click(open_account)
    .into_any_element()
}

pub(in super::super) fn standing_section(ui: Ui<'_>) -> AnyElement {
    let state = ui.handle.session().read(ui.cx).state();
    let good = state.account_standing == Some(ALL_GOOD);
    let adult = state.account_adult;
    let mut rows = Vec::new();
    if adult && !ui.screen.age_notice_closed {
        rows.push(age_banner(ui));
    }
    if adult {
        rows.push(age_row(ui));
    }
    rows.push(standing_row(ui, good));
    page_section(ui, tr("settings.account.account_standing"), rows)
}
