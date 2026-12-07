use gpui::{App, AppContext, Context, Entity, Window};
use selixyyap_core::application::{Action, Application};
use selixyyap_gpui_kit::TextInput;
use selixyyap_gpui_session::Session;
use selixyyap_gpui_words::WordBubble;

use super::form::{fields, form};
use crate::common::{Answer, Dialog, Host, Sheet, leaving};

pub(crate) struct NewPost {
    pub(super) title: Entity<TextInput>,
    pub(super) body: Entity<TextInput>,
    pub(super) words: Entity<WordBubble>,
}

impl Dialog for NewPost {
    type Key = String;

    fn key(app: &Application) -> Option<String> {
        app.state.new_post().map(|post| post.room.clone())
    }

    fn open(session: &Entity<Session>, _: &mut Window, cx: &mut Context<'_, Host<Self>>) -> Self {
        let (title, body) = fields(session, cx);
        let words = cx.new(|cx| WordBubble::new(session.clone(), body.clone(), |_| false, cx));
        Self { title, body, words }
    }

    fn input(&self) -> Option<Entity<TextInput>> {
        Some(self.title.clone())
    }

    fn answer(&mut self, answer: Answer, app: &Application, _: &App) -> Option<Action> {
        let post = app.state.new_post().filter(|post| !post.posting)?;
        match answer {
            Answer::Dismiss if post.leaving => Some(Action::StayInNewPost),
            Answer::Dismiss => Some(Action::CloseNewPost),
            Answer::Submit if !post.leaving => Some(Action::CreatePost),
            Answer::Submit | Answer::Step(_) => None,
        }
    }

    fn view(
        &mut self,
        session: &Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet {
        let post = session.read(cx).app().state.new_post().cloned();
        match post {
            Some(post) if post.leaving => leaving(
                "new-post-leaving",
                (|| Action::StayInNewPost, || Action::LeaveNewPost),
                cx,
            ),
            Some(post) => form(self, &post, session, cx),
            None => Sheet::new("new-post"),
        }
    }
}
