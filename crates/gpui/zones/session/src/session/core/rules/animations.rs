use gpui::Context;
use selixyyap_gpui_kit::{Animations, Stickers, animations};
use selixyyap_layout::Animate;

use crate::session::Session;

impl Session {
    pub(in crate::session) fn watch_animations(&self, cx: &mut Context<'_, Self>) {
        self.share_animations(cx);
        cx.observe_self(|session, cx| session.share_animations(cx))
            .detach();
    }

    fn share_animations(&self, cx: &mut Context<'_, Self>) {
        let shown = &self.state().discord_display;
        let animate = self.layout.prefs.animate;
        let wanted = Animations {
            reduced: animate == Animate::Never,
            gifs: shown.gif_auto_play.unwrap_or(true),
            emoji: shown.animate_emoji.unwrap_or(true),
            stickers: match shown.animate_stickers {
                Some(1) => Stickers::Interaction,
                Some(2) => Stickers::Never,
                _ => Stickers::Always,
            },
            lists: animate == Animate::Always,
        };
        if animations(cx) != wanted {
            cx.set_global(wanted);
            cx.refresh_windows();
        }
    }
}
