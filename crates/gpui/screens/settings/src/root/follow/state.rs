use gpui::{Context, Window};
use selixyyap_core::application::{Action, UserSettingsPage};

use crate::{pages::Section, root::Settings};

impl Settings {
    pub(in crate::root) fn follow(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if self.open && self.section == Section::Plugins {
            let bridges = &self.session.read(cx).state().bridges;
            self.plugins.link.follow(bridges.iter());
            cx.notify();
        }
        let state = self.session.read(cx).state();
        if state.profile_editor.is_some() && !self.open {
            self.open = true;
            self.section = Section::Profile;
            self.before = window.focused(cx);
            window.focus(&self.focus);
            cx.notify();
        } else if state.profile_editor.is_none() && self.open && self.section == Section::Profile {
            self.section = Section::Account;
            cx.notify();
        }
    }

    pub(in crate::root) fn follow_asked_page(
        &mut self,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(page) = self.session.read(cx).state().user_settings_page else {
            return;
        };
        let section = match page {
            UserSettingsPage::ActivityPrivacy => Section::ActivityPrivacy,
        };
        self.dispatch(Action::ShowUserSettingsPage(None), cx);
        self.show(window, cx);
        self.select(section, cx);
    }

    pub(in crate::root) fn sync_section(&mut self, cx: &mut Context<'_, Self>) {
        if self.section == Section::Account {
            self.dispatch(Action::CountDevices, cx);
            self.dispatch(Action::ReadStanding, cx);
        }
        if self.section == Section::Notifications {
            self.dispatch(Action::ReadEmails, cx);
        }
        if self.section == Section::Plugins {
            self.plugins.refresh(self.session.read(cx).root());
        }
        let has_editor = self.session.read(cx).state().profile_editor.is_some();
        if self.section == Section::Profile {
            if !has_editor {
                self.dispatch(Action::EditProfile, cx);
            }
        } else if has_editor {
            self.dispatch(Action::CloseProfileEditor, cx);
        }
    }
}
