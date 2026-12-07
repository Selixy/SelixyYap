// La page Amis : l'onglet montré, la recherche, la liste de l'onglet et l'ajout d'ami.

use gpui::{
    AppContext, Context, Entity, FocusHandle, Focusable, IntoElement, ParentElement, Render,
    Styled, Window, div, px,
};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{Page, Scrollbar, Scroller, TextInput, metrics};
use selixyyap_gpui_session::Session;

use super::{
    header::header,
    lists::{Opened, blocked, contacts, friend_menu, pending, search},
    panes::{active_now, add_friend},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::pages::friends) enum Tab {
    #[default]
    Online,
    All,
    Pending,
    Blocked,
    Add,
}

pub(in crate::pages) struct Friends {
    pub(in crate::pages::friends) session: Entity<Session>,
    pub(in crate::pages::friends) filter: Entity<TextInput>,
    pub(in crate::pages::friends) name: Entity<TextInput>,
    pub(in crate::pages::friends) tab: Tab,
    pub(in crate::pages::friends) menu: Option<Opened>,
    pub(in crate::pages::friends) focus: FocusHandle,
}

impl Friends {
    pub(in crate::pages) fn new(
        session: Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        let filter = cx.new(|cx| {
            TextInput::new(cx)
                .bare()
                .placeholder(tr("contacts.header.search"))
        });
        let hint = tr("contacts.request.username_or_identifier");
        let name = cx.new(|cx| TextInput::new(cx).bare().placeholder(hint));
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        cx.observe(&filter, |_, _, cx| cx.notify()).detach();
        cx.observe(&name, |_, _, cx| cx.notify()).detach();
        Self {
            session,
            filter,
            name,
            tab: Tab::default(),
            menu: None,
            focus: cx.focus_handle(),
        }
    }

    pub(in crate::pages::friends) fn show(&mut self, tab: Tab, cx: &mut Context<'_, Self>) {
        let entering = tab == Tab::Add && self.tab != Tab::Add;
        let leaving = tab != Tab::Add && self.tab == Tab::Add;
        self.tab = tab;
        let action = match (entering, leaving) {
            (true, _) => Some(Action::OpenAddFriend),
            (_, true) => Some(Action::CloseAddFriend),
            _ => None,
        };
        if let Some(action) = action {
            self.session
                .update(cx, |session, cx| session.dispatch(action, cx));
        }
        cx.notify();
    }
}

impl Render for Friends {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        Session::sync_later(&self.session, window);
        let filter = self.filter.read(cx).text().to_owned();
        let focused = self.filter.focus_handle(cx).is_focused(window);
        let body = match self.tab {
            Tab::Add => div()
                .flex()
                .flex_1()
                .min_h_0()
                .child(add_friend(self, cx))
                .child(active_now(self, cx))
                .into_any_element(),
            tab => {
                let rows = match tab {
                    Tab::Online => contacts(self, &filter, true, cx),
                    Tab::All => contacts(self, &filter, false, cx),
                    Tab::Pending => pending(&self.session, &filter, cx),
                    _ => blocked(&self.session, &filter, cx),
                };
                let list = div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .child(search(self.filter.clone(), focused, cx))
                    .child(
                        Scroller::new("friends-list")
                            .bar(Scrollbar::Auto)
                            .flex_1()
                            .pl(px(metrics::LIST_ROW_INSET))
                            .pr(px(metrics::LIST_ROW_TRAILING_INSET))
                            .children(rows),
                    );
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(list)
                    .child(active_now(self, cx))
                    .into_any_element()
            }
        };
        div()
            .flex()
            .flex_col()
            .flex_1()
            .size_full()
            .child(Page::new().header(header(self, cx)).child(body))
            .children(friend_menu(self, cx))
    }
}
