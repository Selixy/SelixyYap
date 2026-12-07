use gpui::{App, Div, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, theme};

fn look(tag: &str) -> Option<(Icon, &'static str)> {
    Some(match tag {
        "better_than_you" => (
            Icon::Ribbon,
            "profile.game_tag.better_than_you",
        ),
        "casual" => (
            Icon::Ribbon,
            "profile.game_tag.casual",
        ),
        "expert" => (
            Icon::Ribbon,
            "profile.game_tag.expert",
        ),
        "intermediate" => (
            Icon::Ribbon,
            "profile.game_tag.intermediate",
        ),
        "kind_of_hate_it" => (
            Icon::ThumbsDown,
            "profile.game_tag.kind_of_hate_it",
        ),
        "kind_of_love_it" => (
            Icon::ThumbsUp,
            "profile.game_tag.kind_of_love_it",
        ),
        "looking_for_group" => (
            Icon::Friends,
            "profile.game_tag.looking_for_group",
        ),
        "looking_for_tips" => (
            Icon::Friends,
            "profile.game_tag.looking_for_tips",
        ),
        "looking_to_discuss" => (
            Icon::Friends,
            "profile.game_tag.looking_to_discuss",
        ),
        "love_it" => (
            Icon::ThumbsUp,
            "profile.game_tag.love_it",
        ),
        "obsessed" => (
            Icon::ThumbsUp,
            "profile.game_tag.obsessed",
        ),
        "open_to_play" => (
            Icon::Friends,
            "profile.game_tag.open_to_play",
        ),
        "open_to_teach" => (
            Icon::Friends,
            "profile.game_tag.open_to_teach",
        ),
        "rage_quitting" => (
            Icon::ThumbsDown,
            "profile.game_tag.rage_quitting",
        ),
        _ => return None,
    })
}

pub(super) fn tags(names: &[String], cx: &App) -> Div {
    let theme = theme(cx);
    let chips = names.iter().filter_map(|name| look(name)).map(|(icon, key)| {
        div()
            .flex_none()
            .h(px(metrics::BOARD_TAG_HEIGHT))
            .flex()
            .items_center()
            .gap(px(metrics::SPACE_XXS))
            .pl(px(metrics::BOARD_TAG_LEFT))
            .pr(px(metrics::BOARD_TAG_RIGHT))
            .rounded(px(metrics::RADIUS_SM))
            .border_1()
            .border_color(color(theme.border_normal))
            .text_size(px(metrics::BOARD_TAG_TEXT))
            .font_weight(gpui::FontWeight::MEDIUM)
            .child(
                Glyph::new(icon)
                    .size(metrics::BOARD_TAG_ICON)
                    .color(color(theme.muted)),
            )
            .child(tr(key))
    });
    div()
        .flex()
        .flex_wrap()
        .gap(px(metrics::SPACE_XXS))
        .children(chips)
}
