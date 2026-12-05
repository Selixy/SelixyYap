use std::{rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, Context, Corner, Div, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, Stateful, Styled, Window, div, point, px,
};
use selixyyap_core::application::{Action, ProfileTab, ProfileView};
use selixyyap_gpui_kit::{Decor, Modal, ModalSize, Popout, Scroller, color, metrics, theme};
use selixyyap_gpui_session::Session;
use selixyyap_profile::room_for_frame;

use super::{
    PersonCard,
    face::{Acts, Foot, Press, account_foot, face, press, status_menu, switch_menu},
    tabs::tabs,
};
use crate::{
    overlay::escapes,
    people::profile::{SHEET, SheetLook, edge, frame_layers, framed, profile_scope},
};

const WIDTH: f32 = metrics::PROFILE_POPOUT_WIDTH;
const HEIGHT_SHARE: f32 = 0.9;

fn close(session: &Entity<Session>) -> impl Fn(&mut Window, &mut App) + 'static {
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

    fn content(
        &mut self,
        view: &Arc<ProfileView>,
        look: &SheetLook,
        width: f32,
        cx: &Context<'_, Self>,
    ) -> Div {
        let closing = close(&self.session);
        let mut acts = self.acts(view, !view.large, cx);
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
            .child(face(&mut self.sheet, view, look, acts, width, cx))
    }

    fn popout(
        &self,
        content: Div,
        effect: Option<Stateful<Div>>,
        framing: (&SheetLook, &ProfileView),
        window: &Window,
    ) -> AnyElement {
        let viewport = window.viewport_size();
        let gap = px(metrics::SPACE_MD);
        let (corner, at) = if framing.1.account {
            let spacing = px(metrics::ACCOUNT_PANEL_SPACING);
            let rise = px(metrics::ACCOUNT_PANEL_HEIGHT) + spacing + spacing;
            (Corner::BottomLeft, point(spacing, viewport.height - rise))
        } else {
            let (corner, x) = if self.anchor.x > viewport.width / 2. {
                (Corner::TopRight, self.anchor.x - gap)
            } else {
                (Corner::TopLeft, self.anchor.x + gap)
            };
            (corner, point(x, self.anchor.y))
        };
        let room = viewport.height * HEIGHT_SHARE;
        let card_width = WIDTH + edge(&framing.1.profile);
        let card = div()
            .relative()
            .group(SHEET)
            .flex()
            .flex_col()
            .w(px(card_width))
            .max_h(room)
            .overflow_hidden()
            .child(Scroller::new("person-card-body").child(content))
            .children(effect);
        let (look, view) = framing;
        let card = framed(look, &view.profile, card, WIDTH, f32::from(room));
        let closing = close(&self.session);
        let (open, menu) = (self.status.open.is_some(), self.status.menu.clone());
        Popout::new("person-card", at)
            .anchor(corner)
            .on_dismiss(move |window, cx| {
                let pointer = window.mouse_position();
                if !(open && menu.get().is_some_and(|menu| menu.contains(&pointer))) {
                    closing(window, cx);
                }
            })
            .child(card)
            .into_any_element()
    }
}

impl Render for PersonCard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let root = div().absolute();
        let Some(view) = self.session.read(cx).state().profile.clone() else {
            return root;
        };
        Session::sync_later(&self.session, window);
        let _scope = profile_scope(&view.profile);
        let look = SheetLook::in_session(&self.session, &view, color(theme(cx).raised), cx);
        let effect = self.sheet.effect(&view, &look);
        let width = if view.large {
            metrics::PROFILE_FULL_WIDTH
        } else {
            WIDTH
        };
        let content = self.content(&view, &look, width, cx);
        if !view.large {
            let right = px(metrics::ACCOUNT_PANEL_SPACING + WIDTH + edge(&view.profile));
            let status = view
                .account
                .then(|| status_menu(&self.session, &self.status, right, cx))
                .flatten();
            let switch = view
                .account
                .then(|| switch_menu(&self.session, &self.status, (right, &look.chat), cx))
                .flatten();
            return root
                .child(self.popout(content, effect, (&look, &*view), window))
                .children(status)
                .children(switch);
        }
        let pick =
            |pane| -> Press { Rc::new(cx.listener(move |card, _, _, cx| card.choose(pane, cx))) };
        let panes = tabs(&view, &look.chat, self.pane, pick, cx);
        let framed = room_for_frame(f32::from(window.viewport_size().height));
        let profile = view.profile.clone();
        let modal = Modal::new("person-modal")
            .size(ModalSize::Large)
            .on_dismiss(close(&self.session))
            .decorate(move |width, room| {
                let (back, front) = match framed {
                    true => frame_layers(&look, &profile, f32::from(width), f32::from(room), true),
                    false => (Vec::new(), Vec::new()),
                };
                Decor { back, front }
            })
            .child(
                div()
                    .flex()
                    .gap(px(metrics::SPACE_LG))
                    .child(
                        div()
                            .relative()
                            .group(SHEET)
                            .flex_none()
                            .child(content)
                            .children(effect),
                    )
                    .child(panes),
            );
        root.child(modal)
    }
}
