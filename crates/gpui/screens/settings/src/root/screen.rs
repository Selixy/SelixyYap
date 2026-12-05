use gpui::{
    AppContext, Context, Entity, FocusHandle, ScrollAnchor, ScrollHandle, Subscription, Window,
    point, px,
};
use selixyyap_gpui_kit::TextInput;
use selixyyap_gpui_profile::ProfileEditor;
use selixyyap_gpui_session::{Request, Session};

use super::Revealed;
use crate::{common::Dropdown, frame::make_search, pages::Section};

pub(crate) const ROWS_STEP: usize = 20;

pub struct Settings {
    pub(crate) session: Entity<Session>,
    pub(crate) profile: Entity<ProfileEditor>,
    pub(crate) section: Section,
    pub(crate) sub: usize,
    pub(crate) dm_scope: Option<String>,
    pub(crate) rows_shown: usize,
    pub(crate) sounds_open: bool,
    pub(crate) open: bool,
    pub(crate) menu: Option<Dropdown>,
    pub(crate) search: Entity<TextInput>,
    pub(crate) scroll: ScrollHandle,
    pub(crate) nav: ScrollHandle,
    pub(crate) nav_anchor: ScrollAnchor,
    pub(crate) nav_follow: bool,
    pub(crate) reveal: Revealed,
    pub(super) focus: FocusHandle,
    pub(super) before: Option<FocusHandle>,
    _watch: Subscription,
}

impl Settings {
    pub fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        let profile = cx.new(|cx| ProfileEditor::new(session.clone(), window, cx));
        cx.observe_in(&session, window, |screen, _, window, cx| {
            screen.follow(window, cx);
        })
        .detach();
        cx.subscribe_in(
            &session,
            window,
            |screen, _, request: &Request, window, cx| {
                if *request == Request::UserSettings {
                    screen.show(window, cx);
                }
            },
        )
        .detach();
        let (search, watch) = make_search(cx);
        let nav = ScrollHandle::new();
        let nav_anchor = ScrollAnchor::for_handle(nav.clone());
        let mut screen = Self {
            session,
            profile,
            section: Section::Account,
            sub: 0,
            dm_scope: None,
            rows_shown: ROWS_STEP,
            sounds_open: false,
            open: false,
            menu: None,
            search,
            scroll: ScrollHandle::new(),
            nav,
            nav_anchor,
            nav_follow: false,
            reveal: Revealed::default(),
            focus: cx.focus_handle(),
            before: None,
            _watch: watch,
        };
        screen.follow(window, cx);
        screen
    }

    pub fn show(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if !self.open {
            self.open = true;
            self.nav_follow = true;
            self.before = window.focused(cx);
            window.focus(&self.focus);
            self.sync_section(cx);
            cx.notify();
        }
    }

    pub fn select(&mut self, section: Section, cx: &mut Context<'_, Self>) {
        if self.section != section {
            if self.section == Section::Appearance {
                self.end_preview(cx);
            }
            self.section = section;
            self.nav_follow = true;
            self.sub = 0;
            self.scroll.set_offset(point(px(0.), px(0.)));
            self.sync_section(cx);
            cx.notify();
        }
    }

    pub(crate) fn go_to(&mut self, index: usize, cx: &mut Context<'_, Self>) {
        self.sub = index;
        self.scroll.scroll_to_top_of_item(index);
        cx.notify();
    }
}
