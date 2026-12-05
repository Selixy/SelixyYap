use gpui::{
    Context, Div, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, Window,
    canvas, div, px,
};
use selixyyap_call::voice_description;
use selixyyap_chat::ChatContext;
use selixyyap_gpui_kit::{Scrollbar, ScrollbarOverlay, color, metrics, theme};

use super::CallStage;
use crate::{
    common::joins_muted,
    screen::stage::{bar::controls, tiles::grid},
};

impl CallStage {
    fn measure(cx: &mut Context<'_, Self>) -> Div {
        let view = cx.entity();
        let measure = canvas(
            move |bounds, window, cx| {
                if view.read(cx).area == bounds.size {
                    return;
                }
                let view = view.clone();
                window.on_next_frame(move |_, cx| {
                    view.update(cx, |stage, cx| stage.measured(bounds.size, cx));
                });
            },
            |_, (), _, _| {},
        );
        div().absolute().inset_0().child(measure.size_full())
    }

    pub(super) fn call_panel(
        &mut self,
        chat: ChatContext,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Div {
        let muted = joins_muted(&self.session, cx);
        let state = self.session.read(cx).state();
        let said = div()
            .flex_none()
            .px(px(metrics::SPACE_MD))
            .pt(px(metrics::SPACE_MD))
            .text_center()
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .text_color(color(theme(cx).muted))
            .child(voice_description(state, muted));
        let tiles = grid(self, &chat, window, cx);
        let measure = Self::measure(cx);
        let bar = ScrollbarOverlay::new("call-grid-bar", self.scroll.clone())
            .kind(Scrollbar::ThinFade);
        let area = div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(measure)
            .child(
                div()
                    .id("call-grid")
                    .absolute()
                    .inset_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(tiles),
            )
            .child(bar);
        div()
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .child(said)
            .child(area)
            .child(controls(&self.session, cx))
    }
}
