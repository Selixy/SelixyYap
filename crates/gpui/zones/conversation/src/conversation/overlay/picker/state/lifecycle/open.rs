use gpui::{Context, Focusable, Pixels, Point, Window};
use selixyyap_core::chat::Reacts;

use crate::conversation::{
    common::editing,
    overlay::picker::{Open, Picker, PickerTab, Request, Target},
};

impl Picker {
    pub(crate) fn toggle(
        &mut self,
        request: Request,
        click: Option<Point<Pixels>>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let dismissed = self.dismissed.take();
        if click.is_some() && dismissed == click.map(|click| (request.tab, click)) {
            return;
        }
        match &self.open {
            Some(open) if open.request.target != request.target => self.show(request, window, cx),
            Some(open) if open.request.tab == request.tab => self.close(window, cx),
            Some(_) => self.switch(request.tab, window, cx),
            None => self.show(request, window, cx),
        }
    }

    pub(crate) fn show(
        &mut self,
        mut request: Request,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.close(window, cx);
        let state = self.session.read(cx).state();
        if let Target::React(item) = &request.target
            && !state
                .room_of(item)
                .is_some_and(|room| state.reacts_in(room) == Reacts::Any)
        {
            return;
        }
        let tabs = request.target == Target::Composer && state.can_pick_gifs() && !editing(state);
        if !tabs {
            request.tab = PickerTab::Emoji;
        }
        let room = state.selected.clone();
        let tab = request.tab;
        self.open = Some(Open {
            request,
            tabs,
            room,
            back: window.focused(cx),
        });
        self.enter(tab, cx);
        window.focus(&self.search.focus_handle(cx));
        cx.notify();
    }
}
