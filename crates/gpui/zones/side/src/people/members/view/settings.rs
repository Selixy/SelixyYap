// Le menu de la roue dentée du panneau Activité : explication et masquage des cartes.

use gpui::{AnyElement, Context, Corner, Entity, IntoElement, ParentElement, point, px};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{Icon, Menu, MenuItem, Popout, metrics};
use selixyyap_gpui_session::Session;

use super::Members;

impl Members {
    pub(super) fn toggle_activity_menu(&mut self, cx: &mut Context<'_, Self>) {
        let below = point(
            px(metrics::ACTIVITY_HEADER_BUTTON),
            px(metrics::ACTIVITY_HEADER_BUTTON + metrics::SPACE_XS),
        );
        self.activity_menu = match self.activity_menu {
            Some(_) => None,
            None => Some(self.activity_gear.get() + below),
        };
        cx.notify();
    }

    pub(super) fn activity_settings(&self, cx: &mut Context<'_, Self>) -> Option<AnyElement> {
        let at = self.activity_menu?;
        let hidden = self.session.read(cx).state().activity_cards_hidden;
        let session = self.session.clone();
        let dismiss = cx.entity();
        let about = about_entry(self.session.clone());
        let hide = MenuItem::new("activity-hide", tr("members.hide_activity_cards"))
            .icon(Icon::EyeOff)
            .checked(hidden)
            .on_click(move |_, _, cx| {
                session.update(cx, |session, cx| {
                    session.dispatch(Action::ActivityCardsHidden(!hidden), cx);
                });
            });
        let menu = Menu::new("activity-settings-menu")
            .item(about)
            .item(hide)
            .on_dismiss(move |_, cx| {
                dismiss.update(cx, |members, cx| {
                    members.activity_menu = None;
                    cx.notify();
                });
            });
        Some(
            Popout::new("activity-settings-popout", at)
                .anchor(Corner::TopRight)
                .bare()
                .child(menu)
                .into_any_element(),
        )
    }
}

fn about_entry(session: Entity<Session>) -> MenuItem {
    MenuItem::new("activity-about", tr("members.about_recent_activity"))
        .icon(Icon::CircleInfoFilled)
        .on_click(move |_, _, cx| {
            session.update(cx, |session, cx| {
                session.dispatch(Action::ActivityAbout(true), cx);
            });
        })
}
