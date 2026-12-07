use std::{rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, ClickEvent, Div, InteractiveElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use selixyyap_chat::text::{Look, RichText};
use selixyyap_core::application::ProfileView;
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{color, metrics, theme};

use super::{
    body::identity,
    foot::{Foot, foot_element},
};
use crate::people::profile::{
    HeaderShape, ProfilePanel, SheetLook, connections, member_since, modal_wrap, popout_wrap,
    role_chips, titled, top,
};

pub type Press = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

pub struct Acts {
    pub foot: Foot,
    pub enlarge: Option<Press>,
    pub fields: Option<Fields>,
    pub games: Option<AnyElement>,
    pub friends_since: Option<String>,
}

pub struct Fields {
    pub name: AnyElement,
    pub pronouns: AnyElement,
    pub bio: AnyElement,
    pub extras: Vec<AnyElement>,
}

pub fn face(
    panel: &mut ProfilePanel,
    view: &Arc<ProfileView>,
    look: &SheetLook,
    acts: Acts,
    width: f32,
    cx: &App,
) -> Div {
    let profile = &view.profile;
    let mut fields = acts.fields;
    let bio = panel.bio(view).filter(|_| fields.is_none()).map(|body| {
        let style = Look {
            size: metrics::SMALL_TEXT_SIZE,
            line_height: metrics::SMALL_LINE_HEIGHT,
            ink: color(theme(cx).text),
        };
        RichText::new("profile-bio", body, look.chat.clone(), style)
    });
    let since = look.dated.then(|| member_since(view, cx)).flatten();
    let own = view.large || !matches!(acts.foot, Foot::Message(_));
    let foot = foot_element(acts.foot, &profile.name, view.large, cx);
    let (above, below) = if view.large {
        (Some(foot), None)
    } else {
        (None, Some(foot))
    };
    let typed = fields.take();
    let linked = (view.large && typed.is_none())
        .then(|| connections(&profile.connections, cx))
        .flatten();
    let (name, pronouns, bio_input, extras) = match typed {
        Some(fields) => (
            Some(fields.name),
            Some(fields.pronouns),
            Some(fields.bio),
            fields.extras,
        ),
        None => (None, None, None, Vec::new()),
    };
    let body = div()
        .flex()
        .flex_col()
        .map(|body| match view.large {
            true => body
                .gap(px(metrics::PROFILE_MODAL_SECTION_GAP))
                .pl(px(metrics::PROFILE_MODAL_FACE_LEFT))
                .pr(px(metrics::PROFILE_MODAL_BODY_END))
                .pb(px(metrics::PROFILE_MODAL_FACE_LEFT)),
            false => body
                .gap(px(metrics::SPACE_MD))
                .p(px(metrics::SPACE_MD))
                .pt(px(metrics::SPACE_SM)),
        })
        .child(identity(view, look, own, (name, pronouns), cx))
        .children(above)
        .children(acts.games)
        .children(bio_input.map(|input| titled(tr("profile.face.bio"), view.large, cx).child(input)))
        .children(bio)
        .children(since)
        .children(acts.friends_since.map(|date| {
            titled(tr("profile.body.friends_since"), view.large, cx).child(
                div()
                    .text_size(px(metrics::SMALL_TEXT_SIZE))
                    .line_height(px(metrics::SMALL_LINE_HEIGHT))
                    .child(date),
            )
        }))
        .children(role_chips(profile, cx))
        .children(linked)
        .children(extras)
        .children(below);
    let shape = if view.large {
        HeaderShape::MODAL
    } else {
        HeaderShape::POPOUT
    };
    let content = div()
        .relative()
        .flex()
        .flex_col()
        .w(px(width))
        .child(
            div()
                .id("person-top")
                .when_some(acts.enlarge, |top, press| {
                    top.cursor_pointer()
                        .on_click(move |event, window, cx| press(event, window, cx))
                })
                .child(top(profile, look, shape, cx)),
        )
        .child(body);
    if view.large {
        modal_wrap(profile, content, cx)
    } else {
        popout_wrap(profile, content, cx)
    }
}

pub fn press(
    session: &gpui::Entity<selixyyap_gpui_session::Session>,
    actions: impl Fn() -> Vec<selixyyap_core::application::Action> + 'static,
) -> Press {
    let session = session.clone();
    Rc::new(move |_, _, cx| {
        for action in actions() {
            session.update(cx, |session, cx| session.dispatch(action, cx));
        }
    })
}
