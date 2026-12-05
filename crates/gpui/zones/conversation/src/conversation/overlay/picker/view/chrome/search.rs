use gpui::{Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{application::GifView, i18n::tr};
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, color, metrics, theme};

use crate::conversation::overlay::picker::{Picker, PickerTab};

pub(in crate::conversation::overlay::picker::view) fn search(
    picker: &Picker,
    tab: PickerTab,
    cx: &Context<'_, Picker>,
) -> impl IntoElement + use<> {
    let view = picker.session.read(cx).state().gifs.view;
    let gifs = tab == PickerTab::Gifs;
    let back = (gifs && view != GifView::Home).then(|| {
        IconButton::new("picker-back", Icon::ChevronLeft)
            .size(ButtonSize::Sm)
            .tooltip(tr("common.back"))
            .on_click(cx.listener(|picker, _, _, cx| picker.back(cx)))
    });
    let theme = theme(cx);
    let title = (gifs && view == GifView::Trending).then(|| {
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude()
            .flex()
            .items_center()
            .bg(color(theme.raised))
            .font_weight(FontWeight::BOLD)
            .child(tr("picker.gifs.trending_gifs"))
    });
    let field = div()
        .relative()
        .flex_1()
        .min_w_0()
        .child(picker.search.clone())
        .children(title);
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .px(px(metrics::SPACE_MD))
        .pt(px(metrics::SPACE_SM))
        .pb(px(metrics::SPACE_SM))
        .children(back)
        .child(field)
}
