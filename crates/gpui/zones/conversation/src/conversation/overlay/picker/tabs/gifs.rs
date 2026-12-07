use gpui::{
    AnyElement, Context, Corners, FontWeight, InteractiveElement, IntoElement, ObjectFit,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, div, prelude::FluentBuilder,
    px, transparent_black, white,
};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_expressions::{GifBoard, GifItem, Rect, Scroll};
use selixyyap_gpui_kit::{
    Button, ButtonKind, ButtonSize, Glyph, Icon, Motion, animated, border_wash_color, color,
    metrics, theme,
};
use selixyyap_theme::backdrop::STRONG_BORDER_WASH;

use super::grid::{MARGIN, placed, star};
use crate::conversation::overlay::picker::{Picker, pictures::Draw};

const SCRIM: f32 = 0.7216;
const SCRIM_HOVERED: f32 = 0.833;
const BRAND_FADE: f32 = 0.8;
const BRAND_FADE_HOVERED: f32 = 0.88;
const HOVER_RADIUS: f32 = 5.0;

fn label(item: &GifItem) -> Option<(Option<Icon>, SharedString)> {
    match item {
        GifItem::Favorites(_) => Some((None, tr("common.favorites").into())),
        GifItem::Trending(_) => Some((
            Some(Icon::TrendingUp),
            tr("picker.gifs.trending_gifs").into(),
        )),
        GifItem::Term { name, .. } => Some((None, name.clone().into())),
        GifItem::Gif { .. } | GifItem::Placeholder | GifItem::Suggestions => None,
    }
}

fn veil(item: &GifItem, hovered: bool, cx: &Context<'_, Picker>) -> Option<gpui::Div> {
    let (icon, words) = label(item)?;
    let theme = theme(cx);
    let (mut fade, rest, over) = if matches!(item, GifItem::Favorites(_)) {
        (color(theme.accent), BRAND_FADE, BRAND_FADE_HOVERED)
    } else {
        (color(theme.sunken), SCRIM, SCRIM_HOVERED)
    };
    fade.a = if hovered { over } else { rest };
    let edge = border_wash_color(STRONG_BORDER_WASH, cx);
    let icon = icon.map(|icon| Glyph::new(icon).size(metrics::ICON_MEDIUM).color(white()));
    Some(
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(metrics::SPACE_XXS))
            .rounded(px(metrics::RADIUS_XS))
            .border_1()
            .border_color(transparent_black())
            .when(hovered, |veil| {
                veil.border_color(edge).rounded(px(HOVER_RADIUS))
            })
            .bg(fade)
            .text_color(white())
            .font_weight(FontWeight::SEMIBOLD)
            .children(icon)
            .child(div().min_w_0().truncate().child(words)),
    )
}

fn tile(
    index: usize,
    at: Rect,
    item: &GifItem,
    draw: &mut Draw<'_>,
    cx: &Context<'_, Picker>,
) -> AnyElement {
    let hovered = draw.hover == Some(index);
    let image = draw.picture(item.src()).map(|image| {
        let corners = Corners::all(px(metrics::RADIUS_XS));
        animated(
            ("picker-gif-picture", index),
            Motion::Media,
            image,
            ObjectFit::Cover,
            corners,
        )
    });
    let favorite = match item {
        GifItem::Gif { favorite, .. } if hovered => Some(star(index, *favorite, cx)),
        _ => None,
    };
    let shown = placed(at)
        .id(("picker-gif", index))
        .overflow_hidden()
        .rounded(px(metrics::RADIUS_XS))
        .bg(color(theme(cx).sunken))
        .children(image)
        .children(veil(item, hovered, cx))
        .children(favorite);
    if matches!(item, GifItem::Placeholder) {
        return shown.into_any_element();
    }
    shown
        .cursor_pointer()
        .on_hover(cx.listener(move |picker, over, _, cx| picker.point(index, *over, cx)))
        .on_click(
            cx.listener(move |picker, event: &gpui::ClickEvent, window, cx| {
                picker.press(index, event.modifiers().shift, window, cx);
            }),
        )
        .into_any_element()
}

fn suggestions(at: Rect, terms: &[String], cx: &Context<'_, Picker>) -> AnyElement {
    let chips = terms.iter().enumerate().map(|(index, term)| {
        let name = term.clone();
        Button::new(("picker-term", index), term.clone())
            .kind(ButtonKind::Secondary)
            .size(ButtonSize::Xs)
            .on_click(cx.listener(move |picker, _, _, cx| {
                picker.show_gifs(Action::SearchGifCategory(name.clone()), cx);
            }))
    });
    placed(at)
        .flex()
        .flex_col()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .text_color(color(theme(cx).secondary))
        .child(tr("picker.gifs.your_perfect_gif_is_in_another_castle_tr"))
        .child(
            div()
                .flex()
                .flex_wrap()
                .justify_center()
                .gap(px(metrics::SPACE_XS))
                .children(chips),
        )
        .into_any_element()
}

pub(in crate::conversation::overlay::picker) fn gif_tiles(
    board: &GifBoard,
    draw: &mut Draw<'_>,
    scroll: Scroll,
    cx: &Context<'_, Picker>,
) -> Vec<AnyElement> {
    let app = draw.app;
    let terms = &app.state.gifs.suggestions;
    board
        .grid
        .in_sight(scroll, MARGIN)
        .map(|(index, shown)| match &shown.item {
            GifItem::Suggestions => suggestions(shown.at, terms, cx),
            item => tile(index, shown.at, item, draw, cx),
        })
        .collect()
}
