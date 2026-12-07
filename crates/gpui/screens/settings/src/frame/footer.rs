use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, Hsla, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_core::{
    i18n::tr,
    selixyyap_discord::{client::build_number, version_hash::version_hash},
};
use selixyyap_gpui_kit::metrics;

use crate::common::{Dropdown, MenuHost, NAV_FOOTER_GAP, Pick, Ui, open_support};

const PRIVACY: &str = "https://discord.com/privacy";
const TERMS: &str = "https://discord.com/terms";
const CHANNEL: &str = "stable";

fn more_picks() -> Vec<Pick> {
    vec![
        Pick::new(tr("settings.footer.whats_new"), |_, _, _| {}).disabled(true),
        Pick::new(tr("settings.footer.acknowledgements"), |_, _, _| {}).disabled(true),
        Pick::new(tr("settings.footer.support"), open_support),
    ]
}

fn words(
    ui: Ui<'_>,
    (id, text): (&'static str, &'static str),
    ink: Hsla,
    press: Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>,
) -> Vec<AnyElement> {
    let count = text.split(' ').count();
    text.split(' ')
        .enumerate()
        .map(|(index, word)| {
            let press = press.clone();
            let shown = if index + 1 < count {
                format!("{word}\u{a0}")
            } else {
                word.to_owned()
            };
            div()
                .id((id, index))
                .cursor_pointer()
                .text_color(ink)
                .child(shown)
                .on_click(move |event, window, cx| press(event, window, cx))
                .into_any_element()
        })
        .chain(std::iter::once(bullet(ui, id)))
        .collect()
}

fn bullet(ui: Ui<'_>, id: &'static str) -> AnyElement {
    div()
        .id((id, usize::MAX))
        .mx(px(metrics::FOOTNOTE_BULLET_MARGIN))
        .text_color(ui.ink(|theme| theme.secondary))
        .child("•")
        .into_any_element()
}

fn links(ui: Ui<'_>) -> AnyElement {
    let link = ui.ink(|theme| theme.link);
    let more = ui.handle.act(|screen, event, _| {
        screen.open_menu(Dropdown::new(event.position(), more_picks()));
    });
    let mut parts = words(
        ui,
        ("footer-privacy", tr("settings.footer.privacy_policy")),
        link,
        Rc::new(|_, _, cx| cx.open_url(PRIVACY)),
    );
    parts.extend(words(
        ui,
        ("footer-terms", tr("settings.footer.terms_of_service")),
        link,
        Rc::new(|_, _, cx| cx.open_url(TERMS)),
    ));
    parts.push(
        div()
            .id("footer-more")
            .cursor_pointer()
            .child(tr("common.more"))
            .on_click(more)
            .into_any_element(),
    );
    div().flex().flex_wrap().children(parts).into_any_element()
}

pub(crate) fn nav_footer(ui: Ui<'_>) -> AnyElement {
    let hash = version_hash().map(|hash| format!(" ({hash})"));
    let version = format!(
        "{CHANNEL} {}{}",
        build_number(),
        hash.unwrap_or_default()
    );
    div()
        .flex()
        .flex_col()
        .pt(px(NAV_FOOTER_GAP))
        .text_size(px(metrics::FOOTNOTE_TEXT_SIZE))
        .line_height(px(metrics::FOOTNOTE_LINE_HEIGHT))
        .text_color(ui.ink(|theme| theme.secondary))
        .child(version)
        .child(links(ui))
        .into_any_element()
}
