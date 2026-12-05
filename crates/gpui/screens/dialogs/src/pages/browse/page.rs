use gpui::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use selixyyap_core::i18n::tr;
use selixyyap_dialogs::{browse_empty, browse_lines};
use selixyyap_gpui_kit::{HeaderBar, Icon, Page, Scroller, TextInput, metrics};
use selixyyap_gpui_session::Session;

use super::lines::line;
use crate::common::note;

pub(in crate::pages) struct Browse {
    session: Entity<Session>,
    filter: Entity<TextInput>,
}

impl Browse {
    pub(in crate::pages) fn new(
        session: Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        let hint = tr("browse_channels.search_channels");
        let filter = cx.new(|cx| TextInput::new(cx).placeholder(hint));
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        cx.observe(&filter, |_, _, cx| cx.notify()).detach();
        Self { session, filter }
    }
}

impl Render for Browse {
    fn render(&mut self, _: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let filter = self.filter.read(cx).text().to_owned();
        let Some(browse) = self.session.read(cx).state().browse.clone() else {
            return div();
        };
        let lines: Vec<_> = browse_lines(&browse, &filter)
            .into_iter()
            .enumerate()
            .map(|(index, shown)| line(&self.session, index, shown, cx))
            .collect();
        let empty = lines.is_empty().then(|| note(browse_empty(&filter), cx));
        let list = Scroller::new("browse-list")
            .flex_1()
            .px(px(metrics::SPACE_MD))
            .pb(px(metrics::SPACE_MD))
            .children(lines)
            .children(empty);
        let search = div()
            .flex_none()
            .p(px(metrics::SPACE_MD))
            .child(self.filter.clone());
        let header = HeaderBar::new()
            .icon(Icon::Hash)
            .title(tr("browse_channels.browse_channels"));
        div()
            .flex()
            .flex_col()
            .flex_1()
            .size_full()
            .child(Page::new().header(header).child(search).child(list))
    }
}
