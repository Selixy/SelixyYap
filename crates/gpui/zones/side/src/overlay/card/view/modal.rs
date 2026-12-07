use std::rc::Rc;

use gpui::{
    AnyElement, Context, Div, InteractiveElement, ParentElement, Stateful, Styled, Window, div, px,
};
use selixyyap_core::application::ProfileView;
use selixyyap_gpui_kit::{Decor, Modal, ModalSize, Scroller, metrics};
use selixyyap_profile::room_for_frame;

use super::content::close;
use crate::{
    overlay::card::{PersonCard, face::Press, tabs::tabs},
    people::profile::{SHEET, SheetLook, frame_layers},
};

fn height(window: &Window) -> f32 {
    let room = f32::from(window.viewport_size().height) * metrics::MODAL_HEIGHT_SHARE;
    metrics::PROFILE_MODAL_HEIGHT.min(room)
}

fn over_card(layers: Vec<AnyElement>, card: f32) -> Vec<AnyElement> {
    if layers.is_empty() {
        return layers;
    }
    let inset = px(metrics::PROFILE_MODAL_PADDING + metrics::PROFILE_MODAL_BORDER);
    let held = div()
        .absolute()
        .left(inset)
        .top(inset)
        .w(px(metrics::PROFILE_FULL_WIDTH))
        .h(px(card))
        .children(layers);
    vec![gpui::IntoElement::into_any_element(held)]
}

impl PersonCard {
    pub(super) fn full(
        &self,
        view: &ProfileView,
        look: SheetLook,
        (content, effect): (Div, Option<Stateful<Div>>),
        window: &Window,
        cx: &Context<'_, Self>,
    ) -> Modal {
        let pick =
            |pane| -> Press { Rc::new(cx.listener(move |card, _, _, cx| card.choose(pane, cx))) };
        let account = self.session.read(cx).state().discord_user.as_deref();
        let own = account == Some(view.profile.id.as_str());
        let unfold = |index| -> Press {
            Rc::new(cx.listener(move |card, _, _, cx| {
                card.unfolded.push(index);
                cx.notify();
            }))
        };
        let shown = (self.pane, own);
        let state = self.session.read(cx).state();
        let known = (
            &look.chat,
            look.cosmetics,
            state.friends.as_slice(),
            state.voice_places.as_ref(),
        );
        let panes = tabs(view, known, shown, (pick, &self.unfolded, unfold), cx);
        let framed = room_for_frame(f32::from(window.viewport_size().height));
        let profile = view.profile.clone();
        let tall = height(window);
        let card = tall - metrics::PROFILE_MODAL_PADDING;
        let column = div()
            .relative()
            .group(SHEET)
            .flex()
            .flex_col()
            .flex_none()
            .w(px(metrics::PROFILE_FULL_WIDTH))
            .h(px(card))
            .child(Scroller::new("person-modal-card").child(content.min_h(px(card))))
            .children(effect);
        Modal::new("person-modal")
            .size(ModalSize::Profile)
            .flush(tall)
            .on_dismiss(close(&self.session))
            .decorate(move |_, _| {
                let (back, front) = match framed {
                    true => {
                        let width = metrics::PROFILE_FULL_WIDTH;
                        frame_layers(&look, &profile, width, card, true)
                    }
                    false => (Vec::new(), Vec::new()),
                };
                Decor {
                    back: over_card(back, card),
                    front: over_card(front, card),
                }
            })
            .child(
                div()
                    .flex()
                    .pt(px(metrics::PROFILE_MODAL_PADDING))
                    .pl(px(metrics::PROFILE_MODAL_PADDING))
                    .pr(px(metrics::PROFILE_MODAL_PADDING))
                    .child(column)
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .h(px(card))
                            .pt(px(metrics::PROFILE_MODAL_TABS_TOP))
                            .pl(px(metrics::PROFILE_MODAL_COLUMN_GAP))
                            .child(panes),
                    ),
            )
    }
}
