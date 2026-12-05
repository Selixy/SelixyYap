use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, FontWeight, InteractiveElement, IntoElement,
    ParentElement, ScrollHandle, SharedString, Styled, Window, black, div, hsla, point,
    prelude::FluentBuilder, px,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, Scrollbar, Scroller, Separator, metrics};

use super::{NavGroup, nav::column};
use crate::ui::{PAGE_LEAD, PAGE_TOP, PAGE_WIDTH, SECTION_GAP, Ui};

const DIM: f32 = 0.5;
const SHADOW_ALPHA: f32 = 0.24;
const SHADOW_OFFSET: f32 = 12.0;
const SHADOW_BLUR: f32 = 24.0;

pub struct SettingsWindow {
    pub title: SharedString,
    pub header: AnyElement,
    pub search: AnyElement,
    pub groups: Vec<NavGroup>,
    pub sections: Vec<AnyElement>,
    pub scroll: ScrollHandle,
    pub nav: ScrollHandle,
}

fn bar<S>(
    ui: Ui<'_, S>,
    title: SharedString,
    close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .h(px(metrics::HEADER_HEIGHT))
        .pl(px(metrics::SPACE_MD))
        .pr(px(metrics::SPACE_XS))
        .border_b(px(metrics::BORDER))
        .border_color(ui.ink(|theme| theme.outline_chat))
        .child(
            div()
                .truncate()
                .text_size(px(metrics::TEXT_SIZE))
                .line_height(px(metrics::NAV_LINE_HEIGHT))
                .font_weight(FontWeight::MEDIUM)
                .child(title),
        )
        .child(
            IconButton::new("settings-close", Icon::X)
                .size(ButtonSize::Sm)
                .tooltip(tr("common.close"))
                .on_click(close),
        )
        .into_any_element()
}

fn page(sections: Vec<AnyElement>, scroll: &ScrollHandle) -> AnyElement {
    Scroller::new("settings-page")
        .track(scroll)
        .bar(Scrollbar::Auto)
        .children(sections.into_iter().enumerate().map(|(index, section)| {
            let top = if index == 0 {
                PAGE_TOP + PAGE_LEAD
            } else {
                SECTION_GAP
            };
            div()
                .w_full()
                .max_w(px(PAGE_WIDTH))
                .mx_auto()
                .px(px(metrics::SPACE_MD))
                .when(index > 0, |column| column.child(Separator::horizontal()))
                .child(div().pt(px(top)).pb(px(SECTION_GAP)).child(section))
                .into_any_element()
        }))
        .into_any_element()
}

impl SettingsWindow {
    pub fn view<S>(
        self,
        ui: Ui<'_, S>,
        close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> AnyElement {
        let shadow = BoxShadow {
            color: hsla(0., 0., 0., SHADOW_ALPHA),
            offset: point(px(0.), px(SHADOW_OFFSET)),
            blur_radius: px(SHADOW_BLUR),
            spread_radius: px(0.),
        };
        let content = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(ui.ink(|theme| theme.panel))
            .child(bar(ui, self.title, close))
            .child(page(self.sections, &self.scroll));
        let window = div()
            .flex()
            .flex_1()
            .max_w(px(metrics::SETTINGS_MAX_WIDTH))
            .h_full()
            .overflow_hidden()
            .rounded(px(metrics::RADIUS_MD))
            .border(px(metrics::BORDER))
            .border_color(ui.ink(|theme| theme.outline_chat))
            .shadow(vec![shadow])
            .text_color(ui.ink(|theme| theme.text))
            .text_size(px(metrics::TEXT_SIZE))
            .occlude()
            .child(column(ui, self.header, self.search, self.groups, &self.nav))
            .child(content);
        div()
            .id("settings-scrim")
            .occlude()
            .flex()
            .justify_center()
            .size_full()
            .p(px(metrics::SETTINGS_MARGIN))
            .bg(black().opacity(DIM))
            .child(window)
            .into_any_element()
    }
}
