use std::sync::Arc;

use gpui::{App, Context, Div, Entity, InteractiveElement, ParentElement, Styled, Window, div};
use selixyyap_core::application::{Action, ProfileTab, ProfileView};
use selixyyap_gpui_session::Session;

use crate::{
    overlay::{
        card::{
            PersonCard,
            face::{Acts, Foot, account_foot, card_games, face, friends_since, press},
        },
        escapes,
    },
    people::profile::SheetLook,
};

pub(super) fn close(session: &Entity<Session>) -> impl Fn(&mut Window, &mut App) + 'static {
    let session = session.clone();
    move |_, cx| {
        session.update(cx, |session, cx| {
            session.dispatch(Action::CloseProfile, cx);
        });
    }
}

impl PersonCard {
    fn acts(&self, view: &ProfileView, enlarge: bool, cx: &Context<'_, Self>) -> Acts {
        let user = view.profile.id.clone();
        let own = self.session.read(cx).state().discord_user.as_deref() == Some(user.as_str());
        let foot = if own {
            Foot::Edit(press(&self.session, || {
                vec![Action::CloseProfile, Action::EditProfile]
            }))
        } else {
            Foot::Message(press(&self.session, move || {
                vec![Action::CloseProfile, Action::MessagePerson(user.clone())]
            }))
        };
        Acts {
            foot,
            fields: None,
            games: None,
            friends_since: None,
            enlarge: enlarge.then(|| {
                press(&self.session, || {
                    vec![
                        Action::EnlargeProfile,
                        Action::OpenProfileTab(ProfileTab::Activity),
                    ]
                })
            }),
        }
    }

    pub(super) fn content(
        &mut self,
        view: &Arc<ProfileView>,
        look: &SheetLook,
        width: f32,
        cx: &Context<'_, Self>,
    ) -> Div {
        let closing = close(&self.session);
        let mut acts = self.acts(view, !view.large, cx);
        if !view.large && matches!(acts.foot, Foot::Message(_)) {
            acts.games = card_games(&self.session, &view.profile, &look.chat, cx);
        }
        if view.large {
            let state = self.session.read(cx).state();
            acts.friends_since = friends_since(&state.friends, &view.profile.id);
        }
        if view.account
            && let Foot::Edit(edit) = acts.foot
        {
            acts.foot = account_foot(self, view, (edit, &look.chat), cx);
        }
        div()
            .track_focus(self.hold.handle())
            .on_key_down(move |event, window, cx| {
                if escapes(event) {
                    cx.stop_propagation();
                    closing(window, cx);
                }
            })
            .flex()
            .flex_col()
            .w_full()
            .child(face(&mut self.sheet, view, look, acts, width, cx).flex_1())
    }
}
