use gpui::{
    Context, Div, InteractiveElement, IntoElement, ParentElement, Render, Styled, Window, div,
    list, px,
};
use selixyyap_chat::Surface;
use selixyyap_core::{application::Search, discord::parse_server, i18n::tr};
use selixyyap_gpui_kit::{HeaderBar, Panel, PanelEdge, ScrollbarOverlay, metrics};
use selixyyap_gpui_session::Session;

use super::{
    Results,
    commands::{closing, jump},
    title,
};
use crate::{
    found::common::{entry_card, jumping, note, send, waiting},
    overlay::escapes,
};

const WIDTH: f32 = 418.;

impl Results {
    fn body(&self, search: &Search, cx: &Context<'_, Self>) -> Div {
        let body = div().flex().flex_col().flex_1().min_h_0();
        let error = search.error.as_ref().map(|error| note(None, error, false, cx));
        if search.results.is_empty() {
            return match error {
                Some(error) => body.child(error),
                None if search.loading => body.child(waiting(tr("common.searching"), cx)),
                None if parse_server(&search.place).is_some() => body.child(note(
                    None,
                    tr("search.nothing_in_this_server_matches_try_other"),
                    false,
                    cx,
                )),
                None => body.child(note(
                    None,
                    tr("search.nothing_in_this_conversation_matches_try"),
                    false,
                    cx,
                )),
            };
        }
        let mut chat = jumping(&self.session, Surface::Search, jump, cx);
        chat.found = Some(search.query.as_str().into());
        let entries = self.feed.entries();
        let found = list(self.list.clone(), move |index, _, cx| {
            let card = entries
                .get(index)
                .map(|entry| entry_card(entry, chat.clone(), cx));
            div()
                .w_full()
                .pl(px(metrics::SPACE_MD))
                .pr(px(metrics::SPACE_MD + metrics::SCROLLBAR_WIDTH))
                .children(card)
                .into_any_element()
        });
        let found = found.flex_1().w_full().pt(px(metrics::SPACE_MD));
        let bar = ScrollbarOverlay::new("search-bar", self.list.clone()).on(found);
        body.children(error).child(bar)
    }

    fn more(search: &Search, cx: &Context<'_, Self>) -> Option<Div> {
        if search.results.is_empty() || !search.more() || !search.loading {
            return None;
        }
        let row = div().flex().flex_none().justify_center();
        Some(row.p(px(metrics::SPACE_XS)).child(waiting(tr("common.loading"), cx)))
    }
}

impl Render for Results {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let Some(search) = self.session.read(cx).state().search_shown() else {
            return div().into_any_element();
        };
        Session::sync_later(&self.session, window);
        let header = HeaderBar::new().title(title(search));
        let close = send(&self.session, closing);
        let content = div()
            .track_focus(&self.focus)
            .on_key_down(move |event, window, cx| {
                if escapes(event) {
                    cx.stop_propagation();
                    close(window, cx);
                }
            })
            .flex()
            .flex_col()
            .size_full()
            .child(self.body(search, cx))
            .children(Self::more(search, cx));
        Panel::new(WIDTH)
            .edge(PanelEdge::Start)
            .header(header)
            .child(content)
            .into_any_element()
    }
}
