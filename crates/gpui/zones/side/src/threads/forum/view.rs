use gpui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement, Render, Styled, Window, div, list,
    px,
};
use selixyyap_core::i18n::{fill, tr};
use selixyyap_gpui_kit::{
    ButtonKind, ButtonSize, Level, Scrollbar, ScrollbarOverlay, color, ground, metrics, theme,
};
use selixyyap_gpui_session::Session;
use selixyyap_side::forum_empty_words;

use super::{Forum, card::post_card};
use crate::{found::note, threads::common::loading_line};

impl Forum {
    fn invitation(&self, channel: &str, cx: &Context<'_, Self>) -> AnyElement {
        let theme = theme(cx);
        let title = div()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(color(theme.text))
            .child(tr("forum.start_the_conversation"));
        let words = div()
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .line_height(px(metrics::SMALL_LINE_HEIGHT))
            .child(fill(
                tr("forum.what_would_you_like_to_talk_about"),
                &[&channel],
            ));
        let button = self.post_button(
            "forum-create-post",
            tr("forum.create_post"),
            ButtonSize::Md,
            ButtonKind::Secondary,
        );
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(metrics::SPACE_XS))
            .w_full()
            .p(px(metrics::SPACE_MD))
            .rounded(px(metrics::RADIUS_MD))
            .bg(color(theme.raised))
            .text_color(color(theme.secondary))
            .child(title)
            .child(words)
            .child(div().pt(px(metrics::SPACE_XS)).child(button))
            .into_any_element()
    }

    fn body(&self, channel: &str, can_post: bool, cx: &Context<'_, Self>) -> AnyElement {
        if let Some(words) = &self.note {
            return note(None, words.clone(), false, cx).into_any_element();
        }
        if self.empty && !self.searched && can_post {
            return div()
                .w_full()
                .px(px(metrics::SPACE_MD))
                .child(self.invitation(channel, cx))
                .into_any_element();
        }
        if self.empty {
            let words = forum_empty_words(self.searched);
            return note(None, words, false, cx).into_any_element();
        }
        let cards = self.cards.clone();
        let (session, pictures) = (self.session.clone(), self.pictures.clone());
        let posts = list(self.list.clone(), move |index, _, cx| {
            match cards.get(index) {
                Some(card) => post_card(card, &session, &pictures, cx).into_any_element(),
                None => loading_line(cx).into_any_element(),
            }
        });
        ScrollbarOverlay::new("forum-bar", self.list.clone())
            .kind(Scrollbar::Auto)
            .on(posts.flex_1().w_full())
            .into_any_element()
    }
}

impl Render for Forum {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let app = self.session.read(cx).app();
        let state = &app.state;
        if state
            .forum()
            .filter(|_| state.new_post().is_none())
            .is_none()
        {
            return div();
        }
        let channel = state
            .selected_room()
            .map(|room| room.name.clone())
            .unwrap_or_default();
        let can_post = app.can_post();
        Session::sync_later(&self.session, window);
        let column = div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(metrics::SPACE_MD))
            .w_full()
            .px(px(metrics::SPACE_MD))
            .pt(px(metrics::SPACE_LG - metrics::SPACE_XXS))
            .pb(px(metrics::SPACE_MD))
            .child(self.search_card(can_post, cx))
            .child(div().flex().child(self.sort_button(cx)));
        let body = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(self.body(&channel, can_post, cx));
        ground(cx, Level::Chat, theme(cx).chat)
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(column)
            .child(body)
            .children(self.sort_menu(cx))
    }
}
