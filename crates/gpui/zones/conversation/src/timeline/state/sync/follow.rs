use std::time::Duration;

use gpui::{Context, ListOffset, px};

use super::Spring;
use crate::timeline::{Timeline, state::Anchor};

const FLASH: Duration = Duration::from_millis(2600);

impl Timeline {
    pub(super) fn follow(
        &mut self,
        jump: Option<(String, u64)>,
        unread: u64,
        loaded: bool,
        cx: &mut Context<'_, Self>,
    ) -> bool {
        let place = |item: &str| self.rows.iter().position(|row| row.message.item == item);
        let mut target = None;
        let mut glide = false;
        if unread != self.unread_jumped
            && let Some(found) = self.marks.first_unread.as_deref().and_then(place)
        {
            self.unread_jumped = unread;
            target = Some(found);
        }
        if jump != self.jumped
            && let Some((item, count)) = jump.clone()
            && let Some(found) = place(&item)
        {
            self.jumped = jump;
            self.return_to = self.reply_from.take();
            target = Some(found);
            glide = loaded;
            self.start_flash(item.clone(), count, cx);
            self.anchor = Some(Anchor {
                item,
                top: ListOffset::default(),
                tried: None,
                glide: glide.then(Spring::default),
            });
        }
        if let Some(item_ix) = target.filter(|_| !glide) {
            self.list.scroll_to(ListOffset {
                item_ix,
                offset_in_item: px(0.0),
            });
        }
        if let Some(anchor) = self.anchor.as_mut() {
            anchor.top = self.list.logical_scroll_top();
        }
        target.is_some()
    }

    fn start_flash(&mut self, item: String, count: u64, cx: &mut Context<'_, Self>) {
        self.flash = Some((item, count));
        self.flash_end = Some(cx.spawn(async move |timeline, cx| {
            cx.background_executor().timer(FLASH).await;
            timeline
                .update(cx, |timeline, cx| {
                    timeline.flash = None;
                    cx.notify();
                })
                .ok();
        }));
    }
}
