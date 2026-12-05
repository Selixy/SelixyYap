use std::{rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, ClickEvent, Div, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use selixyyap_chat::text::{Look, RichText};
use selixyyap_core::application::ProfileView;
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Button, ButtonKind, Icon, color, metrics, theme};

use super::body::identity;
use crate::people::profile::{
    ProfilePanel, SheetLook, member_since, popout_wrap, role_chips, titled, top,
};

pub type Press = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

pub struct Acts {
    pub foot: Foot,
    pub enlarge: Option<Press>,
    pub fields: Option<Fields>,
}

pub struct Fields {
    pub name: AnyElement,
    pub pronouns: AnyElement,
    pub bio: AnyElement,
    pub extras: Vec<AnyElement>,
}

pub enum Foot {
    Account(AnyElement),
    Edit(Press),
    Message(Press),
    Idle,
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
    let own = !matches!(acts.foot, Foot::Message(_));
    let foot = match acts.foot {
        Foot::Account(menus) => menus,
        Foot::Edit(press) => {
            edit_button(move |event, window, cx| press(event, window, cx)).into_any_element()
        }
        Foot::Message(press) => message_field(
            &profile.name,
            move |event, window, cx| press(event, window, cx),
            cx,
        )
        .into_any_element(),
        Foot::Idle => Button::new("person-idle", tr("profile.face.send_message"))
            .kind(ButtonKind::Secondary)
            .icon(Icon::MessageCircle)
            .disabled(true)
            .into_any_element(),
    };
    let typed = fields.take();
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
        .gap(px(metrics::SPACE_SM))
        .p(px(metrics::SPACE_MD))
        .pt_0()
        .child(identity(view, look, own, (name, pronouns), cx))
        .children(bio_input.map(|input| titled(tr("profile.face.bio"), cx).child(input)))
        .children(bio)
        .children(since)
        .children(role_chips(profile, cx))
        .children(extras)
        .child(foot);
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
                .child(top(profile, look, cx)),
        )
        .child(body);
    popout_wrap(profile, content, cx)
}

const FIELD_HEIGHT: f32 = 44.;

pub fn message_field(
    name: &str,
    open: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let theme = theme(cx);
    let hint: SharedString = tr("profile.face.message_user").replace("{}", name).into();
    div()
        .id("person-message")
        .flex()
        .items_center()
        .h(px(FIELD_HEIGHT))
        .px(px(metrics::SPACE_MD))
        .rounded(px(metrics::RADIUS_SM))
        .bg(color(theme.field))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .text_color(color(theme.muted))
        .cursor_text()
        .on_click(open)
        .child(hint)
}

pub fn edit_button(
    edit: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    Button::new("person-edit-profile", tr("common.edit_profile"))
        .kind(ButtonKind::Secondary)
        .icon(Icon::Pencil)
        .on_click(edit)
        .w_full()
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
