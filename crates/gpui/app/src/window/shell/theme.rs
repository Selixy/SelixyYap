use gpui::Context;
use selixyyap_core::{
    selixyyap_discord::client_theme::{ClientTheme, Standard},
    standard_theme,
};
use selixyyap_gpui_kit::{set_backdrop, theme};
use selixyyap_gpui_settings::choose_theme;

use super::Shell;

#[derive(PartialEq)]
pub(super) struct Followed {
    client: Option<ClientTheme>,
    own: bool,
    dark: bool,
    standard: Option<Standard>,
}

impl Shell {
    pub(super) fn follow_theme(&mut self, cx: &mut Context<'_, Self>) {
        let mut now = {
            let session = self.session.read(cx);
            Followed {
                client: session.app().client_theme(),
                own: session.layout().prefs.own_theme == Some(true),
                dark: theme(cx).dark,
                standard: session.app().discord_standard_theme(),
            }
        };
        if self.followed.as_ref() == Some(&now) {
            return;
        }
        let before = self.followed.as_ref().and_then(|known| known.standard);
        if let Some(standard) = now.standard
            && before.is_some_and(|before| before != standard)
            && !now.own
        {
            self.choose_standard(standard, cx);
            now.dark = theme(cx).dark;
        }
        let painted = self.followed.as_ref().is_some_and(|known| {
            known.client == now.client && known.own == now.own && known.dark == now.dark
        });
        if !painted {
            let gradient = if now.own {
                None
            } else {
                self.session.read(cx).app().client_gradient(now.dark)
            };
            set_backdrop(cx, gradient);
        }
        self.followed = Some(now);
        cx.notify();
    }

    fn choose_standard(&mut self, standard: Standard, cx: &mut Context<'_, Self>) {
        self.session.update(cx, |session, cx| {
            let root = session.root().to_path_buf();
            choose_theme(session.layout_mut(), &root, cx, standard_theme::id(standard));
        });
    }
}
