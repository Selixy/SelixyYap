use std::rc::Rc;

use gpui::{AppContext, Context, Entity, Focusable, Window};
use selixyyap_core::application::{Action, AppState, DiscordLink};
use selixyyap_gpui_kit::{TextInput, TextInputEvent};
use selixyyap_gpui_session::Session;

use super::choose::Opened;
use selixyyap_gpui_kit::Qr;

pub struct SignIn {
    pub(crate) session: Entity<Session>,
    pub(crate) login: Entity<TextInput>,
    pub(crate) password: Entity<TextInput>,
    pub(crate) code: Entity<TextInput>,
    pub(crate) revealed: bool,
    pub(crate) qr: Option<(String, Rc<Qr>)>,
    pub(crate) dismissed_choice: bool,
    pub(crate) menu: Option<Opened>,
}

impl SignIn {
    pub fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        let login = cx.new(|cx| TextInput::new(cx).bare());
        let password = cx.new(|cx| TextInput::new(cx).bare().masked());
        let code = cx.new(|cx| TextInput::new(cx).bare());
        cx.observe(&session, |signin, _, cx| signin.sync(cx))
            .detach();
        for input in [&login, &password, &code] {
            cx.subscribe(input, |signin, _, event, cx| signin.typed(*event, cx))
                .detach();
        }
        window.focus(&login.focus_handle(cx));
        let mut signin = Self {
            session,
            login,
            password,
            code,
            revealed: false,
            qr: None,
            dismissed_choice: false,
            menu: None,
        };
        signin.set_choice(true, cx);
        signin
    }

    fn sync(&mut self, cx: &mut Context<'_, Self>) {
        let state = self.session.read(cx).state();
        let idle = state.discord_link.is_none() && !state.busy && !state.preview;
        let linking = !state.discord_linked || state.adding_account;
        match &state.discord_link {
            Some(DiscordLink::Code(address)) => {
                if self.qr.as_ref().is_none_or(|(shown, _)| shown != address) {
                    self.qr = Qr::of(address).map(|code| (address.clone(), Rc::new(code)));
                }
            }
            _ => self.qr = None,
        }
        let choosing = self.choosing(state);
        if choosing && state.discord_link.is_some() {
            let session = self.session.clone();
            cx.defer(move |cx| {
                session.update(cx, |session, cx| {
                    session.dispatch(Action::CancelDiscordLink, cx);
                });
            });
        }
        if idle && linking && !choosing {
            let session = self.session.clone();
            cx.defer(move |cx| {
                session.update(cx, |session, cx| {
                    if session.state().discord_link.is_none() {
                        session.dispatch(Action::LinkDiscord, cx);
                    }
                });
            });
        }
        cx.notify();
    }

    fn typed(&mut self, event: TextInputEvent, cx: &mut Context<'_, Self>) {
        match event {
            TextInputEvent::Submitted => self.submit(cx),
            TextInputEvent::Changed => {}
            TextInputEvent::Cancelled if self.session.read(cx).state().adding_account => {
                self.send(Action::AddDiscordAccount(false), cx);
            }
            TextInputEvent::Cancelled => {}
        }
    }

    pub(crate) fn choosing(&self, state: &AppState) -> bool {
        !self.dismissed_choice && !state.adding_account && !state.discord_accounts.is_empty()
    }

    pub(crate) fn set_choice(&mut self, shown: bool, cx: &mut Context<'_, Self>) {
        self.dismissed_choice = !shown;
        self.menu = None;
        if shown && !self.session.read(cx).state().adding_account {
            let session = self.session.clone();
            cx.defer(move |cx| {
                session.update(cx, |session, cx| {
                    session.dispatch(Action::CheckDiscordAccounts, cx);
                });
            });
        }
        self.sync(cx);
    }
}
