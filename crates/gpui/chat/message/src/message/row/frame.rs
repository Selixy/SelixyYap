use gpui::{
    AnyElement, App, Hsla, InteractiveElement, IntoElement, MouseButton, ParentElement, RenderOnce,
    SharedString, Styled, Window, div, px,
};
use selixyyap_chat_core::{Density, Surface};
use selixyyap_core::selixyyap_discord::message::EPHEMERAL;
use selixyyap_gpui_kit::{color, metrics, theme};

use super::{
    bar::{Part, actions, pointer, watch},
    flash::flash,
    message::Message,
};
use crate::{
    common::*,
    message::layout::{blocked, compact, cozy, system},
};

struct Backdrop {
    rest: Option<Hsla>,
    hover: Hsla,
    bar: Option<Hsla>,
}

fn backdrop(view: &Message, cx: &App) -> Backdrop {
    let theme = theme(cx);
    let marked = |ink, rest: f32, hover: f32| Backdrop {
        rest: Some(tint(ink, rest)),
        hover: tint(ink, hover),
        bar: Some(color(ink)),
    };
    if view.replying {
        marked(theme.accent, REPLY_ALPHA, REPLY_HOVER_ALPHA)
    } else if view.message.highlighted(view.fresh) {
        marked(theme.loud, MENTION_ALPHA, MENTION_HOVER_ALPHA)
    } else if view.message.flags & EPHEMERAL != 0 {
        marked(theme.accent, EPHEMERAL_ALPHA, EPHEMERAL_HOVER_ALPHA)
    } else {
        Backdrop {
            rest: view.editor.is_some().then(|| color(theme.row_hover)),
            hover: color(theme.row_hover),
            bar: None,
        }
    }
}

pub(crate) fn starts(view: &Message) -> bool {
    let listed = matches!(
        view.ctx.surface,
        Surface::Search | Surface::Pins | Surface::Inbox
    );
    let message = &view.message;
    listed || !view.grouped || message.reply.is_some() || message.used.is_some()
}

fn is_hidden(view: &Message) -> bool {
    view.message.blocked && !view.ctx.is_revealed(&view.message.item, BLOCKED_REVEAL)
}

fn arranged(view: &Message, group: &SharedString, cx: &App) -> AnyElement {
    if is_hidden(view) {
        blocked(view, cx).into_any_element()
    } else if view.message.notice.is_some() {
        system(view, cx).into_any_element()
    } else if view.ctx.density == Density::Compact {
        compact(view, cx).into_any_element()
    } else {
        cozy(view, group, cx).into_any_element()
    }
}

impl RenderOnce for Message {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let group = SharedString::from(self.message.item.clone());
        let pointer = pointer(group.clone(), window, cx);
        let shown = pointer.read(cx).over();
        self.ctx.enter_message(group.clone());
        let look = backdrop(&self, cx);
        let bare = matches!(
            self.ctx.surface,
            Surface::Preview | Surface::Search
        );
        let spaced = starts(&self) && !bare;
        let hover = look.hover;
        let ground = if shown { Some(hover) } else { look.rest };
        let mut row = div()
            .id(group.clone())
            .group(group.clone())
            .relative()
            .w_full()
            .py(px(ROW_PADDING))
            .hover(move |style| style.bg(hover))
            .children(self.flash.map(|sequence| flash(sequence, cx)))
            .child(watch(pointer.clone(), Part::Row))
            .child(arranged(&self, &group, cx));
        if let Some(ground) = ground {
            row = row.bg(ground);
        }
        if let Some(ink) = look.bar {
            let bar = div().absolute().top_0().bottom_0().left_0();
            row = row.child(bar.w(px(BAR_WIDTH)).bg(ink));
        }
        if self.ctx.surface != Surface::Preview {
            let (ctx, item) = (self.ctx.clone(), self.message.item.clone());
            row = row.on_mouse_down(MouseButton::Right, move |event, window, cx| {
                open_menu(&ctx, &item, event.position, window, cx);
            });
        }
        if !is_hidden(&self) {
            row = row.children(actions(&self, shown.then_some(pointer), cx));
        }
        let gap = if spaced { metrics::GROUP_SPACING } else { 0.0 };
        div().w_full().pt(px(gap)).child(row)
    }
}
