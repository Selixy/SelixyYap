use std::ops::Range;

use gpui::{
    AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, Window, div, px,
    uniform_list,
};
use selixyyap_chat::{ChatContext, Surface, people::Avatar};
use selixyyap_core::application::CommandRow;
use selixyyap_gpui_kit::{ListItem, color, theme};
use selixyyap_gpui_session::Session;
use selixyyap_suggest::command_list;

use crate::composer::suggest::{
    Suggest,
    view::rows::{FACE, detail, disc, row},
};

const ROW: f32 = 44.0;
const SHOWN: usize = 8;

fn command(
    item: ListItem,
    choice: CommandRow,
    slashed: bool,
    ctx: &ChatContext,
    cx: &Context<'_, Suggest>,
) -> ListItem {
    let theme = theme(cx);
    let item = match &choice.icon {
        Some(icon) => item.leading(
            Avatar::new(
                SharedString::from(icon.clone()),
                choice.name.clone(),
                ctx.clone(),
            )
            .size(FACE)
            .picture(Some(icon)),
        ),
        None if slashed => {
            let slash = div().text_color(color(theme.accent)).child("/");
            item.leading(disc(color(theme.accent_soft), slash))
        }
        None => item,
    };
    let sigil = if slashed { "/" } else { "" };
    let name = div()
        .text_color(color(theme.text))
        .child(format!("{sigil}{}", choice.name));
    let item = item.label(name).trailing(detail(choice.app, cx)).h(px(ROW));
    if choice.description.is_empty() {
        item
    } else {
        item.sublabel(choice.description)
    }
}

impl Suggest {
    fn command_rows(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Vec<AnyElement> {
        Session::sync_later(&self.session, window);
        let ctx = Session::chat(&self.session, Surface::Preview, cx);
        let session = self.session.read(cx);
        let slashed = session.state().command_draft().is_none();
        let Some((rows, _)) = command_list(session.app()) else {
            return Vec::new();
        };
        let lit = self.found.lit(rows.len());
        rows.into_iter()
            .enumerate()
            .skip(range.start)
            .take(range.len())
            .map(|(index, choice)| {
                let item = row("command", index, lit, cx);
                command(item, choice, slashed, &ctx, cx).into_any_element()
            })
            .collect()
    }
}

pub(in crate::composer::suggest::view) fn commands(
    suggest: &Suggest,
    count: usize,
    cx: &Context<'_, Suggest>,
) -> AnyElement {
    uniform_list("commands", count, cx.processor(Suggest::command_rows))
        .track_scroll(suggest.list.clone())
        .w_full()
        .h(px(count.min(SHOWN) as f32 * ROW))
        .into_any_element()
}
