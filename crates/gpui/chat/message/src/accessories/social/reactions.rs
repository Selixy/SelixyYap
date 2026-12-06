use gpui::{
    AnyElement, App, Corner, FontWeight, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_chat_core::{ChatContext, ChatEvent};
use selixyyap_core::chat::{ChatMessage, Reaction};
use selixyyap_core::reaction_words::reaction_text;
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{
    Glyph, HoverTip, Icon, color, metrics, place_above, rich_bubble, theme,
};

use crate::common::*;

fn hover_tip(
    message: &ChatMessage,
    ctx: &ChatContext,
    reaction: &Reaction,
    cx: &App,
) -> Option<AnyElement> {
    let hover = ctx.hover.as_deref()?;
    let shown = hover.item == message.item && hover.key == reaction.key;
    if !shown || hover.names.is_empty() {
        return None;
    }
    let words = reaction_text(
        &selixyyap_core::emoji::shortcode(&hover.key),
        &hover.names,
        hover.count,
    );
    let content = line()
        .items_center()
        .gap(px(metrics::SPACE_SM))
        .child(emoji(ctx, message, &hover.key, metrics::REACTION_TIP_EMOJI))
        .child(div().child(words.text));
    let (item, key) = (message.item.clone(), reaction.key.clone());
    let (watch, opener) = (ctx.clone(), ctx.clone());
    let bubble = rich_bubble(cx)
        .id(SharedString::from(format!("reaction-tip-{key}")))
        .cursor_pointer()
        .on_hover({
            let (item, key) = (item.clone(), key.clone());
            move |over: &bool, window, cx| {
                let hovered = over.then(|| (item.clone(), key.clone()));
                watch.emit(&ChatEvent::HoverReaction(hovered), window, cx);
            }
        })
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            opener.emit(&ChatEvent::HoverReaction(None), window, cx);
            let event = ChatEvent::ShowReactions {
                item: item.clone(),
                key: key.clone(),
            };
            opener.emit(&event, window, cx);
        })
        .child(content);
    Some(place_above(bubble, metrics::RICH_TOOLTIP_GAP).into_any_element())
}

fn chip(message: &ChatMessage, ctx: &ChatContext, reaction: &Reaction, cx: &App) -> AnyElement {
    let theme = theme(cx);
    let (ground, edge, ink) = if reaction.mine {
        let mut ink = color(theme.accent);
        ink.l = metrics::REACTION_ME_LIGHTNESS;
        (color(theme.accent_soft), color(theme.accent), ink)
    } else {
        let muted = color(theme.muted);
        let fill = muted.opacity(metrics::REACTION_FILL_ALPHA);
        (
            fill,
            muted.opacity(metrics::REACTION_EDGE_ALPHA),
            color(theme.secondary),
        )
    };
    let face = line()
        .h(px(metrics::REACTION_HEIGHT))
        .px(px(metrics::REACTION_PADDING))
        .gap(px(metrics::REACTION_COUNT_GAP))
        .rounded(px(metrics::RADIUS_SM))
        .bg(ground)
        .border_1()
        .border_color(edge)
        .text_size(px(metrics::TEXT_SIZE))
        .child(emoji(ctx, message, &reaction.key, metrics::REACTION_EMOJI))
        .child(
            div()
                .min_w(px(metrics::REACTION_COUNT_WIDTH))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(ink)
                .child(reaction.count.to_string()),
        );
    let id = SharedString::from(format!("reaction-{}", reaction.key));
    let (item, key) = (message.item.clone(), reaction.key.clone());
    let shell = if message.can_react {
        let event = ChatEvent::React {
            item: item.clone(),
            key: key.clone(),
        };
        pressable(id, ctx, event)
    } else {
        div().id(id)
    };
    let watch = ctx.clone();
    let shell = shell.on_hover(move |over: &bool, window, cx| {
        let hovered = over.then(|| (item.clone(), key.clone()));
        watch.emit(&ChatEvent::HoverReaction(hovered), window, cx);
    });
    let tip = hover_tip(message, ctx, reaction, cx);
    shell
        .relative()
        .child(face)
        .children(tip)
        .into_any_element()
}

fn add_reaction_button(message: &ChatMessage, ctx: &ChatContext, cx: &App) -> AnyElement {
    let theme = theme(cx);
    let group = "add-reaction-chip";
    let face = line()
        .h(px(metrics::REACTION_HEIGHT))
        .w(px(metrics::REACTION_ADD_WIDTH))
        .rounded(px(metrics::RADIUS_SM))
        .bg(color(theme.muted).opacity(metrics::REACTION_FILL_ALPHA))
        .border_1()
        .border_color(color(theme.muted).opacity(metrics::REACTION_EDGE_ALPHA))
        .items_center()
        .justify_center()
        .child(
            Glyph::new(Icon::SmilePlus)
                .size(metrics::REACTION_ADD_ICON)
                .color(color(theme.secondary))
                .group_hover(group, color(theme.text)),
        );
    let item = message.item.clone();
    let ctx = ctx.clone();
    let (measured, probe) = measure();
    let button = div()
        .id(group)
        .group(group)
        .relative()
        .cursor_pointer()
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            let anchor = Corner::TopLeft;
            let event = ChatEvent::AddReaction {
                item: item.clone(),
                position: picker_corner(measured.get(), anchor),
                anchor,
            };
            ctx.emit(&event, window, cx);
        })
        .child(face)
        .child(probe);
    let id = SharedString::from(format!("add-reaction-tip-{}", message.item));
    HoverTip::new(id, tr("common.add_reaction"), button).into_any_element()
}

pub(crate) fn reactions(message: &ChatMessage, ctx: &ChatContext, cx: &App) -> Option<AnyElement> {
    if message.reactions.is_empty() {
        return None;
    }
    let mut chips: Vec<_> = message
        .reactions
        .iter()
        .map(|reaction| chip(message, ctx, reaction, cx))
        .collect();
    if message.can_react {
        chips.push(add_reaction_button(message, ctx, cx));
    }
    let shown = div()
        .flex()
        .flex_wrap()
        .gap(px(metrics::REACTION_GAP))
        .py(px(ROW_PADDING))
        .children(chips);
    Some(shown.into_any_element())
}
