use gpui::{Context, Pixels, Window, point, px};

use crate::{common::NAV_FOLLOW_INSET, pages::pinned_lift, root::Settings};

const FOLLOW_MARGIN: f32 = 120.0;

impl Settings {
    pub(crate) fn scroll_nav(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if !std::mem::take(&mut self.nav_follow) {
            return;
        }
        self.nav_anchor.scroll_to(window, cx);
        let nav = self.nav.clone();
        window.on_next_frame(move |_, _| {
            let offset = nav.offset();
            nav.set_offset(point(
                offset.x,
                (offset.y + px(NAV_FOLLOW_INSET)).min(px(0.)),
            ));
        });
    }

    pub(crate) fn lift(&self) -> Pixels {
        px(pinned_lift(self.section))
    }

    pub(crate) fn current_sub(&self) -> usize {
        let view = self.scroll.bounds();
        let shift = self.scroll.offset().y;
        let count = self.section.subs().len();
        if self.scroll.bounds_for_item(0).is_none() {
            return self.sub;
        }
        if self.scroll.max_offset().height > px(0.)
            && self.scroll.offset().y <= -self.scroll.max_offset().height
        {
            return count.saturating_sub(1);
        }
        let line = view.top() + self.lift() + px(FOLLOW_MARGIN);
        (0..count)
            .rev()
            .find(|&index| {
                self.scroll
                    .bounds_for_item(index)
                    .is_some_and(|bounds| bounds.top() + shift <= line)
            })
            .unwrap_or(0)
    }
}
