mod bar;
mod card;
mod side;

use gpui::{
    AnyElement, Context, IntoElement, ParentElement, Styled, black, div, px,
};
use selixyyap_core::{
    application::{Action, ProfileEditor as CoreProfileEditor},
    i18n::tr,
};
use selixyyap_gpui_kit::{Icon, IconButton, Scroller, color, metrics, theme};
use selixyyap_gpui_side::SheetLook;

pub use side::Pane;

use crate::view::ProfileEditor;

impl ProfileEditor {
    pub(in crate::view) fn page(
        &mut self,
        core: &CoreProfileEditor,
        cx: &Context<'_, Self>,
    ) -> Option<AnyElement> {
        let view = self.preview.clone()?;
        let mut look = SheetLook::in_session(&self.session, &view, color(theme(cx).raised), cx);
        look.dated = true;
        let left = self.left_panel(core, &view, &look, cx);
        let card = self.card(&view, &look, cx);
        let side = self.side(core, &view, &look.chat, cx);
        let close = IconButton::new("editor-close", Icon::X)
            .tooltip(tr("common.close"))
            .on_click(cx.listener(|editor, _, _, cx| {
                editor.send(Action::CloseProfileEditor, cx);
            }));
        let columns = div()
            .flex()
            .flex_none()
            .gap(px(metrics::EDITOR_COLUMN_GAP))
            .px(px(metrics::EDITOR_COLUMN_GAP))
            .pt(px(metrics::EDITOR_TOP))
            .child(card)
            .child(side);
        let main = div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(color(theme(cx).chat))
            .child(Scroller::new("editor-main").child(columns))
            .child(
                div()
                    .absolute()
                    .top(px(metrics::SPACE_SM))
                    .right(px(metrics::SPACE_SM))
                    .child(close),
            )
            .child(
                div()
                    .absolute()
                    .bottom(px(metrics::SPACE_LG))
                    .w_full()
                    .flex()
                    .justify_center()
                    .children(self.bar(core, cx)),
            );
        let strip = div()
            .flex_none()
            .w(px(metrics::EDITOR_STRIP))
            .h_full()
            .bg(black().opacity(metrics::EDITOR_STRIP_DIM));
        Some(
            div()
                .flex()
                .size_full()
                .bg(color(theme(cx).rail))
                .child(strip)
                .child(left)
                .child(main)
                .into_any_element(),
        )
    }
}
