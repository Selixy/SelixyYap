use gpui::{Context, Window, point, px};
use selixyyap_core::application::Action;

use super::Settings;
use crate::{common::NAV_FOLLOW_INSET, pages::Section};

const FOLLOW_MARGIN: f32 = 120.0;

impl Settings {
    pub(super) fn follow(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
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

    pub(super) fn sync_section(&mut self, cx: &mut Context<'_, Self>) {
        let has_editor = self.session.read(cx).state().profile_editor.is_some();
        if self.section == Section::Profile {
            if !has_editor {
                self.dispatch(Action::EditProfile, cx);
            }
        } else if has_editor {
            self.dispatch(Action::CloseProfileEditor, cx);
        }
    }

    pub(crate) fn scroll_nav(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if !std::mem::take(&mut self.nav_follow) {
            return;
        }
        self.nav_anchor.scroll_to(window, cx);
        let nav = self.nav.clone();
        window.on_next_frame(move |_, _| {
            let offset = nav.offset();
            nav.set_offset(point(offset.x, (offset.y + px(NAV_FOLLOW_INSET)).min(px(0.))));
        });
    }

    pub(crate) fn current_sub(&self) -> usize {
        let view = self.scroll.bounds();
        let shift = self.scroll.offset().y;
        let count = self.section.subs().len();
        if self.scroll.bounds_for_item(0).is_none() {
            return self.sub;
        }
        if self.scroll.max_offset().height > px(0.)
            && self.scroll.offset().y <= -self.scroll.max_offset().height
        {
            return count.saturating_sub(1);
        }
        (0..count)
            .rev()
            .find(|&index| {
                self.scroll
                    .bounds_for_item(index)
                    .is_some_and(|bounds| bounds.top() + shift <= view.top() + px(FOLLOW_MARGIN))
            })
            .unwrap_or(0)
    }
}
