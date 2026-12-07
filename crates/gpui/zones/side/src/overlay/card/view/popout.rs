use gpui::{
    AnyElement, Corner, Div, InteractiveElement, IntoElement, ParentElement, Stateful, Styled,
    Window, div, point, px,
};
use selixyyap_core::application::ProfileView;
use selixyyap_gpui_kit::{Popout, Scroller, metrics};

use super::content::close;
use crate::{
    overlay::card::PersonCard,
    people::profile::{SHEET, SheetLook, edge, framed},
};

pub(super) const WIDTH: f32 = metrics::PROFILE_POPOUT_WIDTH;
const HEIGHT_SHARE: f32 = 0.9;

impl PersonCard {
    pub(super) fn popout(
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
        let card = framed(look, &view.profile, card, card_width, f32::from(room));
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
