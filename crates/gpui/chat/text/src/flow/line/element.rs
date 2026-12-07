use std::rc::Rc;

use gpui::{
    ClickEvent, Div, ElementId, InteractiveElement, ParentElement, SharedString, Stateful,
    StatefulInteractiveElement, Styled, StyledText, div,
};
use selixyyap_chat_core::{ChatContext, ChatEvent};

use crate::flow::{
    Bind, Composed,
    paint::{Placed, over, under},
    pick::found_ranges,
};

pub(crate) fn line(
    id: ElementId,
    composed: Composed,
    ctx: ChatContext,
    bind: Option<Bind>,
) -> Stateful<Div> {
    let text = SharedString::from(composed.text);
    let styled = StyledText::new(text.clone()).with_runs(composed.runs);
    let found = ctx
        .found
        .as_deref()
        .map(|words| found_ranges(&text, words))
        .unwrap_or_default();
    let placed = Rc::new(Placed {
        text,
        layout: styled.layout().clone(),
        spans: composed.spans,
        insets: composed.insets,
        bind,
        found,
    });
    div()
        .id(id)
        .relative()
        .w_full()
        .child(under(placed.clone()))
        .child(styled)
        .child(over(placed.clone()))
        .on_click(move |event: &ClickEvent, window, cx| {
            let ClickEvent::Mouse(click) = event else {
                return;
            };
            let pressed = placed.link_at(click.down.position);
            let released = placed.link_at(click.up.position);
            let Some(link) = released
                .filter(|_| pressed == released)
                .and_then(|index| placed.spans[index].link.as_deref())
            else {
                return;
            };
            cx.stop_propagation();
            ctx.emit(&ChatEvent::of_link(link), window, cx);
        })
}
