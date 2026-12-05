use gpui::{AnyElement, IntoElement, ParentElement, Styled, px};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{ButtonKind, floating_shadow, metrics};

use crate::common::{Ui, button, label, line};

pub(crate) struct Unsaved {
    pub saving: bool,
    pub may_save: bool,
    pub undo: fn() -> Action,
    pub save: fn() -> Action,
}

impl Unsaved {
    pub fn view(self, ui: Ui<'_>) -> AnyElement {
        let warned = ui.screen.local.warned.is_some();
        let ground = if warned {
            ui.ink(|theme| theme.danger)
        } else {
            ui.ink(|theme| theme.raised)
        };
        let words = label(ui, tr("profile.editor.unsaved_changes")).flex_1();
        let words = if warned {
            words.text_color(ui.ink(|theme| theme.on_danger))
        } else {
            words
        };
        let idle = !self.saving;
        let reset = button(
            "unsaved-reset",
            tr("settings.editor.reset"),
            ButtonKind::Secondary,
            idle.then(|| ui.handle.send(self.undo)),
        );
        let save = button(
            "unsaved-save",
            if self.saving {
                tr("common.saving")
            } else {
                tr("common.save")
            },
            ButtonKind::Primary,
            (self.may_save && idle).then(|| ui.handle.send(self.save)),
        );
        line()
            .p(px(metrics::SPACE_SM))
            .rounded(px(metrics::RADIUS_SM))
            .shadow(floating_shadow())
            .bg(ground)
            .child(words)
            .child(reset)
            .child(save)
            .into_any_element()
    }
}
