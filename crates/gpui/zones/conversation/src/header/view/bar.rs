use gpui::{
    App, Context, FontWeight, IntoElement, ParentElement, Render, SharedString, Styled, Window,
    div, prelude::FluentBuilder, px,
};
use selixyyap_chat::{
    people::{Avatar, Status, rich},
    text::{Look, RichText},
};
use selixyyap_gpui_call::call_buttons;
use selixyyap_gpui_kit::{Glyph, HeaderBar, Icon, color, metrics, theme};
use selixyyap_gpui_session::Session;

use super::tools::tools;
use crate::header::{Facts, Header};

const AVATAR: f32 = metrics::ICON_MEDIUM;

fn crumb(parent: &str, icon: Icon, cx: &App) -> impl IntoElement + use<> {
    let theme = theme(cx);
    let glyph = |icon, size, ink| Glyph::new(icon).size(size).color(color(ink));
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .child(glyph(Icon::Hash, metrics::ICON, theme.muted))
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_color(color(theme.secondary))
                .child(parent.to_owned()),
        )
        .child(glyph(Icon::ChevronRight, metrics::ICON_SMALL, theme.muted))
        .child(glyph(icon, metrics::ICON, theme.muted))
}

impl Header {
    fn face(&self, facts: &Facts) -> Avatar {
        Avatar::new("header-avatar", facts.name.clone(), self.context.clone())
            .size(AVATAR)
            .picture(facts.avatar.as_deref())
            .status(facts.presence.map(Status::from))
            .when_some(facts.person.as_deref(), |face, person| face.user(person))
    }

    fn topic_line(&self, cx: &Context<'_, Self>) -> Option<impl IntoElement + use<>> {
        let body = self.topic.clone()?;
        let look = Look {
            size: metrics::SMALL_TEXT_SIZE,
            line_height: metrics::SMALL_LINE_HEIGHT,
            ink: color(theme(cx).muted),
        };
        let text = RichText::new("header-topic", body, self.context.clone(), look);
        Some(
            div()
                .h(px(metrics::SMALL_LINE_HEIGHT))
                .overflow_hidden()
                .child(text),
        )
    }
}

impl Render for Header {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        Session::sync_later(&self.session, window);
        let Some(facts) = self.facts.as_ref() else {
            return HeaderBar::new();
        };
        let mut bar = HeaderBar::new()
            .title(SharedString::from(facts.name.clone()))
            .pr(px(metrics::SPACE_XS));
        bar = match (&facts.parent, facts.direct) {
            (_, true) => bar.leading(self.face(facts)),
            (Some(parent), false) => bar.leading(crumb(parent, facts.icon, cx)),
            (None, false) => bar.icon(facts.icon),
        };
        if let Some(topic) = self.topic_line(cx) {
            bar = bar.subtitle(topic);
        } else if let Some(status) = facts.status.clone() {
            let ink = color(theme(cx).text);
            let status = rich(&self.context, status);
            bar = bar.status(
                div()
                    .flex()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(ink)
                    .child(status),
            );
        }
        let bar = call_buttons(&self.session, cx)
            .into_iter()
            .fold(bar, HeaderBar::tool);
        tools(self, facts, window, cx)
            .into_iter()
            .fold(bar, HeaderBar::tool)
    }
}
