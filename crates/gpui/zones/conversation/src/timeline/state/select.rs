use std::rc::Rc;

use gpui::{Context, SharedString};
use selixyyap_chat::{Copying, copy_heading, copy_text};

use super::Timeline;

impl Timeline {
    pub(super) fn sync_select(&mut self, cx: &mut Context<'_, Self>) {
        let ctx = self.chat(cx);
        let rows = self.rows.clone();
        let items = rows
            .iter()
            .map(|row| SharedString::from(row.message.item.clone()));
        self.select.set_order(items);
        let ctx_whole = ctx.clone();
        let rows_whole = rows.clone();
        self.select.set_copy(Copying {
            whole: Rc::new(move |item| {
                let row = rows_whole.iter().find(|row| row.message.item == item)?;
                Some(copy_text(&row.message, &ctx_whole, !row.grouped))
            }),
            heading: Rc::new(move |item| {
                let row = rows
                    .iter()
                    .find(|row| row.message.item == item && !row.grouped)?;
                Some(copy_heading(&row.message, &ctx))
            }),
        });
    }
}
