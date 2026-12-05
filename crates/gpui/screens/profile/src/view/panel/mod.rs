mod account;
mod look;
mod tile;

use std::sync::Arc;

use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_core::{
    application::{Action, ProfileEditor as CoreProfileEditor, ProfileView},
    i18n::tr,
};
use selixyyap_gpui_kit::{Glyph, Icon, Scroller, color, metrics, theme};
use selixyyap_gpui_side::SheetLook;

use crate::view::ProfileEditor;

impl ProfileEditor {
    fn switcher(&mut self, core: &CoreProfileEditor, cx: &Context<'_, Self>) -> AnyElement {
        let label = match (&core.server, core.server_name.is_empty()) {
            (Some(_), false) => core.server_name.clone(),
            (Some(_), true) => tr("common.server_profile").to_owned(),
            (None, _) => tr("profile.editor.main_profile").to_owned(),
        };
        let other = core.server.clone();
        let main = core.main();
        div()
            .id("editor-switcher")
            .flex()
            .items_center()
            .gap(px(metrics::SPACE_XXS))
            .h(px(metrics::EDITOR_TOP))
            .flex_none()
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .on_click(cx.listener(move |editor, _, _, cx| {
                let action = match (&other, main) {
                    (Some(server), true) => Action::EditServerProfile(server.clone()),
                    _ => Action::EditProfile,
                };
                editor.send(action, cx);
            }))
            .child(label)
            .child(
                Glyph::new(Icon::ChevronDown)
                    .size(metrics::ICON_SMALL)
                    .color(color(theme(cx).secondary)),
            )
            .into_any_element()
    }

    pub(in crate::view) fn left_panel(
        &mut self,
        core: &CoreProfileEditor,
        view: &Arc<ProfileView>,
        look: &SheetLook,
        cx: &Context<'_, Self>,
    ) -> AnyElement {
        let mut sections = self.account_sections(core, view, look, cx);
        sections.extend(self.look_sections(core, view, look, cx));
        let head = self.switcher(core, cx);
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(metrics::EDITOR_PANEL_WIDTH))
            .h_full()
            .pl(px(metrics::SPACE_MD))
            .bg(color(theme(cx).sidebar))
            .child(head)
            .child(
                Scroller::new("editor-panel").child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(metrics::SPACE_LG))
                        .pb(px(metrics::SPACE_LG))
                        .pr(px(metrics::SPACE_MD))
                        .children(sections),
                ),
            )
            .into_any_element()
    }
}
