use gpui::{
    App, Corner, Div, ParentElement, StatefulInteractiveElement, Styled, Window, anchored,
    deferred, div, point, prelude::FluentBuilder, px,
};
use selixyyap_chat_core::{ChatContext, ChatEvent};
use selixyyap_core::{chat::ChatMessage, i18n::tr, text_preview::markdown_name};
use selixyyap_gpui_kit::{Glyph, Icon, Menu, MenuItem, Tooltip, color, metrics, theme};

use crate::common::*;

const ABOVE_VIEWER: usize = 3;

fn emitting(ctx: &ChatContext, event: ChatEvent) -> impl Fn(&mut Window, &mut App) + use<> {
    let ctx = ctx.clone();
    move |window, cx| ctx.emit(&event, window, cx)
}

fn switch(
    message: &ChatMessage,
    ctx: &ChatContext,
    flag: usize,
) -> impl Fn(&mut Window, &mut App) + use<> {
    let item = message.item.clone();
    emitting(ctx, ChatEvent::Toggle { item, index: flag })
}

fn menu(message: &ChatMessage, ctx: &ChatContext, index: usize) -> Menu {
    let save = emitting(
        ctx,
        ChatEvent::Save {
            item: message.item.clone(),
            index,
        },
    );
    let on = |flag: usize| ctx.is_revealed(&message.item, flag + index);
    let wrap = switch(message, ctx, TEXT_NOWRAP + index);
    let mut menu = Menu::new(("text-menu", index))
        .item(
            MenuItem::new("download", tr("text_preview.download"))
                .on_click(move |_, window, cx| save(window, cx)),
        )
        .item(
            MenuItem::new("word-wrap", tr("text_preview.wrap"))
                .checked(!on(TEXT_NOWRAP))
                .on_click(move |_, window, cx| wrap(window, cx)),
        );
    if markdown_name(&message.attachments[index].name) {
        let source = switch(message, ctx, TEXT_SOURCE + index);
        menu = menu.item(
            MenuItem::new("render-markdown", tr("text_preview.render_markdown"))
                .checked(!on(TEXT_SOURCE))
                .on_click(move |_, window, cx| source(window, cx)),
        );
    }
    let close = switch(message, ctx, TEXT_MENU + index);
    menu.on_dismiss(close)
}

pub(super) fn more(message: &ChatMessage, ctx: &ChatContext, index: usize, cx: &App) -> Div {
    let open = ctx.is_revealed(&message.item, TEXT_MENU + index);
    let event = ChatEvent::Toggle {
        item: message.item.clone(),
        index: TEXT_MENU + index,
    };
    let button = pressable(("text-more", index), ctx, event)
        .when(!open, |button| {
            button.tooltip(Tooltip::text(tr("text_preview.more")))
        })
        .child(
            Glyph::new(Icon::Ellipsis)
                .size(metrics::ICON_SMALL)
                .color(color(theme(cx).text)),
        );
    div()
        .ml(px(metrics::SPACE_MD))
        .mr(px(metrics::SPACE_XXS))
        .children(open.then(|| {
            let above = anchored()
                .anchor(Corner::BottomLeft)
                .snap_to_window()
                .offset(point(px(0.0), px(-metrics::TEXT_PREVIEW_MENU_GAP)))
                .child(menu(message, ctx, index));
            deferred(above).with_priority(ABOVE_VIEWER)
        }))
        .child(button)
}
