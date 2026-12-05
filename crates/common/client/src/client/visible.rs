use crate::client::*;

impl Client {
    pub fn visible(&mut self, first: usize, last: usize, at_end: bool, reads: bool) -> bool {
        if self
            .last_visible
            .is_some_and(|last| last.elapsed() < REPORT_EVERY)
        {
            return false;
        }
        self.last_visible = Some(Instant::now());
        let state = &self.app.state;
        let Some(room) = state.selected.clone() else {
            return true;
        };
        let messages = &state.messages;
        if messages.is_empty() {
            return true;
        }
        let end = messages.len() - 1;
        let first = first.min(end);
        let last = last.max(first).min(end);
        let items = messages
            [first.saturating_sub(VISIBLE_MARGIN)..=(last + VISIBLE_MARGIN).min(end)]
            .iter()
            .map(|message| message.item.clone())
            .collect();
        self.dispatch(Action::VisibleMessages {
            room,
            items,
            at_end,
        });
        self.dispatch(Action::Reading(reads));
        let state = &self.app.state;
        if first < PREFETCH_ROWS && !state.loading_history && !state.history_start && !state.history_failed {
            self.dispatch(Action::Earlier);
        }
        let state = &self.app.state;
        if last + PREFETCH_ROWS >= end
            && state.detached
            && state.room_ready
            && !state.preview
            && !state.loading_later
            && !state.later_failed
        {
            self.dispatch(Action::Later);
        }
        true
    }

    pub fn want_pictures(&mut self, urls: Vec<String>) {
        let urls: Vec<String> = urls
            .into_iter()
            .filter(|url| !url.is_empty() && !self.app.state.pictures.contains_key(url))
            .collect();
        if !urls.is_empty() {
            self.dispatch(Action::LoadPictures(urls));
        }
    }
}
