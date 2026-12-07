use gpui::{
    AnyElement, FontWeight, InteractiveElement, IntoElement, ParentElement, ScrollHandle,
    SharedString, StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};
use selixyyap_gpui_kit::{
    NavItem, NavRail, NavSub, Scrollbar, Scroller, Separator, color, metrics, plain_theme,
};

use super::{NavGroup, NavSection};
use crate::{
    ui::{NAV_INSET, NAV_LIST_INSET, NAV_LIST_TOP, NAV_LIST_WIDTH, NAV_WIDTH, Ui},
    window::model::NavSubSection,
};

const GROUP_GAP: f32 = 8.0;
const SEPARATOR_BOTTOM: f32 = GROUP_GAP - metrics::SPACE_XXS;
const TITLE_TOP: f32 = 8.0;
const TITLE_BOTTOM: f32 = 4.0;

fn subs(subs: Vec<NavSubSection>) -> AnyElement {
    let rows = subs
        .into_iter()
        .map(|sub| {
            let press = sub.press;
            NavSub::new(sub.id, sub.label)
                .selected(sub.selected)
                .on_click(move |event, window, cx| press(event, window, cx))
        })
        .collect();
    div()
        .flex()
        .flex_col()
        .ml(px(metrics::NAV_SUB_TEXT_INSET))
        .child(NavRail::new(rows))
        .into_any_element()
}

fn section(section: NavSection) -> AnyElement {
    let press = section.press;
    let item = NavItem::new(section.id, section.label)
        .icon(section.icon)
        .selected(section.selected)
        .danger(section.danger)
        .on_click(move |event, window, cx| press(event, window, cx));
    div()
        .id(SharedString::from(format!("nav-entry-{}", section.id)))
        .flex()
        .flex_col()
        .when_some(section.anchor, |entry, anchor| {
            entry.anchor_scroll(Some(anchor))
        })
        .child(item)
        .when(section.selected && !section.subs.is_empty(), |entry| {
            entry.child(subs(section.subs))
        })
        .into_any_element()
}

fn group<S>(ui: Ui<'_, S>, index: usize, group: NavGroup) -> AnyElement {
    let title = group.title.map(|title| {
        div()
            .pt(px(TITLE_TOP))
            .pb(px(TITLE_BOTTOM))
            .px(px(metrics::SPACE_XS))
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .line_height(px(metrics::SMALL_LINE_HEIGHT))
            .font_weight(FontWeight::MEDIUM)
            .text_color(ui.ink(|theme| theme.secondary))
            .child(title)
    });
    div()
        .flex()
        .flex_col()
        .gap(px(metrics::SPACE_XXS))
        .pb(px(GROUP_GAP))
        .when(index > 0, |column| {
            column.child(Separator::horizontal().subtle().mb(px(SEPARATOR_BOTTOM)))
        })
        .children(title)
        .children(group.sections.into_iter().map(section))
        .into_any_element()
}

pub(super) fn column<S>(
    ui: Ui<'_, S>,
    (header, search): (AnyElement, AnyElement),
    groups: Vec<NavGroup>,
    footer: Option<AnyElement>,
    nav: &ScrollHandle,
) -> AnyElement {
    let ground = color(plain_theme(ui.cx).chat);
    div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(NAV_WIDTH))
        .h_full()
        .pt(px(metrics::SPACE_MD))
        .pl(px(NAV_INSET))
        .bg(ground)
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .w(px(NAV_LIST_WIDTH))
                .ml(px(NAV_LIST_INSET))
                .child(header)
                .child(div().flex_none().pt(px(metrics::SPACE_XS)).child(search))
                .child(
                    Scroller::new("settings-nav")
                        .track(nav)
                        .bar(Scrollbar::ThinFade)
                        .pt(px(NAV_LIST_TOP))
                        .pb(px(metrics::SPACE_MD))
                        .children(
                            groups
                                .into_iter()
                                .enumerate()
                                .map(|(index, entry)| group(ui, index, entry)),
                        )
                        .children(footer),
                ),
        )
        .into_any_element()
}
