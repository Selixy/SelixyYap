use gpui::{Context, Div, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{Action, Compose},
    i18n::{self, tr},
};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, Icon, IconButton, color, metrics, theme};

use crate::{found::send, threads::panel::state::ThreadPanel};

impl ThreadPanel {
    fn banner(&self, cx: &Context<'_, Self>) -> Option<Div> {
        let state = self.session.read(cx).state();
        let editing = self.editing(cx);
        let (words, ping) = match state.aside_compose() {
            _ if editing => (tr("menus.edit_message").to_owned(), None),
            Some(Compose::Reply {
                author, body, ping, ..
            }) => {
                let line = body.lines().next().unwrap_or_default();
                let key = tr("composer.replying_to_0_1");
                (i18n::fill(key, &[author, &line]), Some(*ping))
            }
            None => return None,
        };
        let ping = ping.map(|ping| {
            let (label, kind) = if ping {
                (tr("composer.on"), ButtonKind::Primary)
            } else {
                (tr("composer.off"), ButtonKind::Secondary)
            };
            let toggle = send(&self.session, || Action::ToggleReplyPing { aside: true });
            Button::new("thread-ping", label)
                .kind(kind)
                .size(ButtonSize::Xs)
                .on_click(move |_, window, cx| toggle(window, cx))
        });
        let (tip, action): (_, fn() -> Action) = if editing {
            (tr("common.cancel"), || Action::CancelEdit)
        } else {
            (tr("composer.cancel_reply"), || Action::CancelAsideCompose)
        };
        let cancel = send(&self.session, action);
        let cancel = IconButton::new("thread-cancel", Icon::X)
            .size(ButtonSize::Xs)
            .tooltip(tip)
            .on_click(move |_, window, cx| cancel(window, cx));
        let banner = div()
            .flex()
            .items_center()
            .gap(px(metrics::SPACE_XS))
            .pb(px(metrics::SPACE_XXS))
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .text_color(color(theme(cx).secondary))
            .child(div().flex_1().min_w_0().truncate().child(words))
            .children(ping)
            .child(cancel);
        Some(banner)
    }

    pub(super) fn composer(&self, cx: &Context<'_, Self>) -> Div {
        let state = self.session.read(cx).state();
        let area = div()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .px(px(metrics::SPACE_SM))
            .pb(px(metrics::SPACE_SM));
        let Some(aside) = &state.aside else {
            return area;
        };
        if state.preview || state.can_write_in(&aside.room) {
            area.children(self.banner(cx)).child(self.input.clone())
        } else if aside.ready {
            area.text_size(px(metrics::SMALL_TEXT_SIZE))
                .text_color(color(theme(cx).muted))
                .child(tr("composer.you_do_not_have_permission_to_send_messa"))
        } else {
            area
        }
    }
}
