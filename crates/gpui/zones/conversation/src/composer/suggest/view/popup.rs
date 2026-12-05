use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Render, Styled, Window,
    deferred, div, px,
};
use selixyyap_chat::{ChatContext, Surface};
use selixyyap_core::{
    emoji::Found,
    i18n::{self, tr},
    mention::Candidate,
};
use selixyyap_gpui_kit::{color, floating_surface, metrics, theme};
use selixyyap_gpui_session::Session;
use selixyyap_suggest::Shown;

use super::{
    commands::commands,
    rows::{emoji, mention, row},
};
use crate::composer::suggest::Suggest;

const SURFACE_LEFT: f32 = 9.0;
const SURFACE_RIGHT: f32 = 16.0;

fn heading(words: String, cx: &Context<'_, Suggest>) -> AnyElement {
    div()
        .px(px(metrics::SPACE_XS))
        .py(px(metrics::SPACE_XXS))
        .mb(px(metrics::SPACE_XS))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .text_color(color(theme(cx).secondary))
        .child(words)
        .into_any_element()
}

fn group(candidate: &Candidate) -> &'static str {
    match (candidate.group, candidate.channel) {
        (false, _) => "common.members_2",
        (true, false) => "common.roles_2",
        (true, true) if candidate.voice => "suggest.voice_channels",
        (true, true) => "suggest.text_channels",
    }
}

impl Suggest {
    fn mentions(
        &self,
        found: &[Candidate],
        ctx: &ChatContext,
        cx: &Context<'_, Self>,
    ) -> Vec<AnyElement> {
        let lit = self.found.lit(found.len());
        let mut list = Vec::new();
        for (index, candidate) in found.iter().enumerate() {
            if index == 0 || group(&found[index - 1]) != group(candidate) {
                list.push(heading(tr(group(candidate)).to_owned(), cx));
            }
            let row = row("mention", index, lit, cx);
            list.push(mention(row, candidate, ctx, cx).into_any_element());
        }
        list
    }

    fn emoji(&self, found: &[Found], ctx: &ChatContext, cx: &Context<'_, Self>) -> Vec<AnyElement> {
        let lit = self.found.lit(found.len());
        let typed = self
            .found
            .emoji_word
            .as_ref()
            .map_or("", |(_, name)| name.as_str());
        let words = i18n::fill(tr("suggest.emoji_matching"), &[&typed]);
        let mut list = vec![heading(words, cx)];
        for (index, found) in found.iter().enumerate() {
            let picture = self.found.emoji_pictures.get(index);
            let picture = picture.and_then(Option::as_deref);
            let row = row("emoji", index, lit, cx);
            list.push(emoji(row, found, picture, ctx).into_any_element());
        }
        list
    }
}

impl Render for Suggest {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        Session::sync_later(&self.session, window);
        let ctx = Session::chat(&self.session, Surface::Preview, cx);
        let session = self.session.clone();
        let app = session.read(cx).app();
        let list = match self.found.shown(app, self.commands_listed(cx)) {
            None => return div(),
            Some(Shown::Commands(rows, words)) => {
                vec![heading(words, cx), commands(self, rows.len(), cx)]
            }
            Some(Shown::Mentions(found)) => self.mentions(found, &ctx, cx),
            Some(Shown::Emoji(found)) => self.emoji(found, &ctx, cx),
        };
        let surface = floating_surface(cx)
            .id("suggestions")
            .occlude()
            .absolute()
            .bottom(px(metrics::SPACE_XS))
            .left(px(SURFACE_LEFT))
            .right(px(SURFACE_RIGHT))
            .flex()
            .flex_col()
            .py(px(metrics::SPACE_XS))
            .children(list);
        div().relative().w_full().child(deferred(surface))
    }
}
