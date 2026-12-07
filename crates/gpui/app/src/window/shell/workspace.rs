use gpui::{
    AnyView, App, AppContext, Context, Div, Entity, ParentElement, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use selixyyap_gpui_call::{CallOverlay, CallStage, covers_conversation};
use selixyyap_gpui_conversation::{Conversation, ConversationEvent, HeaderAnchors};
use selixyyap_gpui_dialogs::{Dialogs, Pages};
use selixyyap_gpui_kit::{color, metrics, theme};
use selixyyap_gpui_nav::{AccountPanel, Rail, Sidebar, SidebarHandle};
use selixyyap_gpui_server_settings::ServerSettings;
use selixyyap_gpui_session::Session;
use selixyyap_gpui_settings::Settings;
use selixyyap_gpui_side::{
    Forum, Members, PersonCard, Pinned, Results, ThreadPanel, Threads, Viewer,
};

use super::Shell;
use crate::{
    system::{FileDrops, file_target},
    window::frame::TITLE_BAR_HEIGHT,
};

pub(super) struct Workspace {
    rail: Entity<Rail>,
    sidebar: Entity<Sidebar>,
    account: Entity<AccountPanel>,
    handle: Entity<SidebarHandle>,
    pinned: Entity<Pinned>,
    threads: Entity<Threads>,
    person: Entity<PersonCard>,
    viewer: Entity<Viewer>,
    call: Entity<CallStage>,
    calls: Entity<CallOverlay>,
    dialogs: Entity<Dialogs>,
    settings: Entity<Settings>,
    server_settings: Entity<ServerSettings>,
    session: Entity<Session>,
    main: AnyView,
    drops: Option<Entity<FileDrops>>,
}

impl Workspace {
    pub(super) fn new(
        session: Entity<Session>,
        window: &mut Window,
        cx: &mut Context<'_, Shell>,
    ) -> Self {
        let anchors = HeaderAnchors::default();
        let header = anchors.clone();
        let conversation = cx.new(|cx| Conversation::new(session.clone(), header, window, cx));
        let members = cx.new(|cx| Members::new(session.clone(), window, cx));
        let hidden = session.read(cx).members_hidden();
        members.update(cx, |members, cx| members.set_hidden(hidden, cx));
        let results = cx.new(|cx| Results::new(session.clone(), window, cx));
        let forum = cx.new(|cx| Forum::new(session.clone(), window, cx));
        let thread = cx.new(|cx| ThreadPanel::new(session.clone(), window, cx));
        let editor = conversation.read(cx).editor();
        thread.update(cx, |thread, _| thread.set_editor(editor));
        let drops =
            (!session.read(cx).offline()).then(|| cx.new(|cx| FileDrops::new(session.clone(), cx)));
        let thread = match &drops {
            Some(drops) => file_target(drops, thread.into(), true, cx),
            None => thread.into(),
        };
        let beside = vec![forum.into(), members.clone().into(), results.into(), thread];
        conversation.update(cx, |conversation, _| conversation.set_beside(beside));
        cx.subscribe(&conversation, move |_, _, event, cx| {
            let ConversationEvent::Members(shown) = event;
            let hidden = !shown;
            members.update(cx, |members, cx| members.set_hidden(hidden, cx));
        })
        .detach();
        let pinned = cx.new(|cx| Pinned::new(session.clone(), window, cx));
        pinned.update(cx, |pinned, _| {
            pinned.set_place(px(TITLE_BAR_HEIGHT), anchors.pins)
        });
        let threads = cx.new(|cx| Threads::new(session.clone(), window, cx));
        threads.update(cx, |threads, _| {
            threads.set_place(px(TITLE_BAR_HEIGHT), anchors.threads)
        });
        let main = match &drops {
            Some(drops) => file_target(drops, conversation.into(), false, cx),
            None => conversation.into(),
        };
        let pages = cx.new(|cx| Pages::new(session.clone(), window, cx));
        pages.update(cx, |pages, _| pages.set_beneath(main));
        Self {
            main: pages.into(),
            drops,
            rail: cx.new(|cx| Rail::new(session.clone(), window, cx)),
            sidebar: cx.new(|cx| Sidebar::new(session.clone(), window, cx)),
            account: cx.new(|cx| AccountPanel::new(session.clone(), window, cx)),
            handle: cx.new(|cx| SidebarHandle::new(&session, cx)),
            pinned,
            threads,
            viewer: cx.new(|cx| Viewer::new(session.clone(), window, cx)),
            call: cx.new(|cx| CallStage::new(session.clone(), window, cx)),
            calls: cx.new(|cx| CallOverlay::new(session.clone(), window, cx)),
            dialogs: cx.new(|cx| Dialogs::new(session.clone(), window, cx)),
            settings: cx.new(|cx| Settings::new(session.clone(), window, cx)),
            server_settings: cx.new(|cx| ServerSettings::new(session.clone(), window, cx)),
            session: session.clone(),
            person: cx.new(|cx| PersonCard::new(session, window, cx)),
        }
    }

    pub(super) fn body(&self, notices: AnyView, cx: &App) -> Div {
        let covered = covers_conversation(self.session.read(cx).state());
        let main = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .border_t(px(metrics::BORDER))
            .border_color(color(theme(cx).outline))
            .child(self.call.clone())
            .when(!covered, |main| {
                let talk = div().flex().flex_1().min_h_0().child(self.main.clone());
                main.child(talk)
            });
        let beside = div()
            .flex()
            .flex_1()
            .min_h_0()
            .child(self.sidebar.clone())
            .child(main);
        let column = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(notices)
            .child(beside);
        div()
            .relative()
            .flex()
            .flex_1()
            .w_full()
            .min_h_0()
            .child(self.rail.clone())
            .child(column)
            .child(self.account.clone())
            .child(self.handle.clone())
    }

    pub(super) fn overlays(&self) -> Vec<AnyView> {
        let mut overlays: Vec<AnyView> = vec![
            self.pinned.clone().into(),
            self.threads.clone().into(),
            self.person.clone().into(),
            self.viewer.clone().into(),
            self.calls.clone().into(),
        ];
        overlays.extend(self.drops.clone().map(AnyView::from));
        overlays.push(self.settings.clone().into());
        overlays.push(self.server_settings.clone().into());
        overlays.push(self.dialogs.clone().into());
        overlays
    }
}
