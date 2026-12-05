use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::application::{Action, ProfileEditor as CoreProfileEditor};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, color, floating_shadow, metrics, theme};

use crate::view::ProfileEditor;

impl ProfileEditor {
    pub(in crate::view) fn bar(
        &mut self,
        core: &CoreProfileEditor,
        cx: &Context<'_, Self>,
    ) -> Option<AnyElement> {
        let changed = core.change().is_some();
        if !changed && !core.saving {
            return None;
        }

        let words = div()
            .flex_1()
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .text_color(color(theme(cx).text))
            .child(tr("profile.editor.unsaved_changes"));

        let idle = !core.saving;
        let may_save = core.too_long().is_none() && core.accent().is_ok() && core.theme().is_ok();

        let reset = Button::new("unsaved-reset", tr("settings.editor.reset"))
            .kind(ButtonKind::Secondary)
            .size(ButtonSize::Sm)
            .disabled(!idle)
            .on_click(cx.listener(|editor, _, _, cx| {
                editor.send(Action::UndoProfileEdits, cx);
            }));

        let save = Button::new(
            "unsaved-save",
            if core.saving {
                tr("common.saving")
            } else {
                tr("common.save")
            },
        )
        .kind(ButtonKind::Primary)
        .size(ButtonSize::Sm)
        .disabled(!may_save || !idle)
        .on_click(cx.listener(|editor, _, _, cx| {
            editor.send(Action::SaveProfile, cx);
        }));

        let bar = div()
            .flex()
            .items_center()
            .gap(px(metrics::SPACE_MD))
            .p(px(metrics::SPACE_SM))
            .rounded(px(metrics::RADIUS_SM))
            .shadow(floating_shadow())
            .bg(color(theme(cx).raised))
            .child(words)
            .child(reset)
            .child(save);

        Some(bar.into_any_element())
    }
}
