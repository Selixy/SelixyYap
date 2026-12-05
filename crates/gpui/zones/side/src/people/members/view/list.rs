use std::ops::Range;

use gpui::{
    AnyElement, Context, Div, IntoElement, ParentElement, ScrollStrategy, Styled, Window, div, px,
    uniform_list,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{
    Level, Panel, PanelEdge, Scrollbar, ScrollbarOverlay, color, metrics, theme,
};

use super::Members;
use crate::people::members::rows::{RowLook, row};

const BOTTOM_PADDING: f32 = 10.;

fn note(text: &'static str, cx: &Context<'_, Members>) -> Div {
    div()
        .p(px(metrics::SPACE_MD))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .text_color(color(theme(cx).muted))
        .child(text)
}

impl Members {
    pub(super) fn list(&mut self, cx: &mut Context<'_, Self>) -> AnyElement {
        let panel = Panel::new(metrics::MEMBERS_WIDTH)
            .level(Level::Low)
            .edge(PanelEdge::Start);
        let state = self.session.read(cx).state();
        let waiting = match &state.members {
            None => tr("members.loading_members"),
            Some(Err(error)) => error,
            Some(Ok(members)) if members.is_empty() => tr("members.no_one_else_has_joined_yet"),
            Some(Ok(members)) => {
                if self.roster.follow(state.selected.as_deref(), members) {
                    self.scroll.scroll_to_item(0, ScrollStrategy::Top);
                }
                let list = uniform_list("members", self.roster.len(), cx.processor(Self::rows))
                    .track_scroll(self.scroll.clone())
                    .flex_1()
                    .pb(px(BOTTOM_PADDING));
                let bar = ScrollbarOverlay::new("members-bar", self.scroll.clone())
                    .kind(Scrollbar::ThinFade)
                    .on(list);
                return panel.child(bar).into_any_element();
            }
        };
        panel.child(note(waiting, cx)).into_any_element()
    }

    fn rows(
        &mut self,
        range: Range<usize>,
        _window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Vec<Div> {
        let look = RowLook::of(&self.session, cx);
        range
            .filter_map(|index| Some(row(&look, index, self.roster.row(index)?)))
            .collect()
    }
}
