// La ligne d'état sous un nom : icône de l'activité, puce, puis statut personnalisé ou activité.

use gpui::{
    AnyElement, App, FontWeight, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_chat_core::ChatContext;
use selixyyap_core::{
    chat::Activities,
    selixyyap_discord::activity::{self, Kind},
};
use selixyyap_gpui_kit::{Glyph, Icon, Tooltip, color, metrics, theme};

use super::rich::rich;
use super::voice::voice_mark;

const PLAYING: u8 = 1;

#[derive(IntoElement)]
pub struct StatusLine {
    id: SharedString,
    chat: ChatContext,
    activities: Activities,
    line: Option<SharedString>,
    voice: Option<SharedString>,
}

impl StatusLine {
    pub fn new(
        id: impl Into<SharedString>,
        chat: &ChatContext,
        activities: &Activities,
        line: Option<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            chat: chat.clone(),
            activities: activities.clone(),
            line,
            voice: None,
        }
    }

    pub fn voice(mut self, channel: Option<SharedString>) -> Self {
        self.voice = channel;
        self
    }
}

fn glyph(kind: u8) -> Option<Icon> {
    Some(match kind {
        PLAYING => Icon::Gamepad,
        2 => Icon::Music,
        3 => Icon::Tv,
        4 => Icon::Video,
        5 => Icon::Trophy,
        _ => return None,
    })
}

fn mark(
    id: SharedString,
    icon: Icon,
    live: bool,
    name: Option<SharedString>,
    cx: &App,
) -> AnyElement {
    let ink = if live {
        theme(cx).live
    } else {
        theme(cx).muted
    };
    let side = metrics::TIME_TEXT_SIZE;
    let shown = Glyph::new(icon).size(side).color(color(ink));
    let Some(name) = name else {
        return shown.into_any_element();
    };
    let tip = move |_: &mut Window, cx: &mut App| {
        let ink = color(theme(cx).text);
        let row = div()
            .flex()
            .items_center()
            .gap(px(metrics::SPACE_XS))
            .child(Glyph::new(icon).size(side).color(ink))
            .child(name.clone());
        row.into_any_element()
    };
    div()
        .id(id)
        .flex_none()
        .child(shown)
        .tooltip(Tooltip::build(tip))
        .into_any_element()
}

fn parts(activities: &Activities, line: Option<&str>) -> (activity::Subline, String) {
    let subline = activity::subline(activities, line);
    let words = subline.name.as_deref().or(line).unwrap_or_default();
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    (subline, words)
}

impl StatusLine {
    pub fn blank(activities: &Activities, line: Option<&str>, voice: bool) -> bool {
        let (subline, words) = parts(activities, line);
        words.is_empty() && glyph(subline.icon).is_none() && !voice
    }
}

impl RenderOnce for StatusLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (subline, words) = parts(
            &self.activities,
            self.line.as_ref().map(SharedString::as_ref),
        );
        let first = self
            .activities
            .iter()
            .find(|activity| activity.kind != Kind::Hang);
        let name = first.map(|activity| SharedString::from(activity.name.to_string()));
        let voice = self.voice.filter(|_| glyph(subline.icon).is_none());
        let with_voice = voice.is_some();
        let mark = match (glyph(subline.icon), voice) {
            (Some(icon), _) => Some(mark(self.id, icon, subline.icon == PLAYING, name, cx)),
            (None, Some(channel)) => Some(voice_mark(self.id, &channel, window, cx)),
            (None, None) => None,
        };
        let bullet = subline.bullet || (with_voice && !words.is_empty());
        let ink = color(theme(cx).muted);
        let text = rich(&self.chat, words).side(metrics::STATUS_EMOJI).flush();
        div()
            .flex()
            .items_center()
            .min_w_0()
            .h(px(metrics::TINY_LINE_HEIGHT))
            .gap(px(metrics::SPACE_XXS))
            .children(mark)
            .children(bullet.then(|| div().flex_none().text_color(ink).child("\u{2022}")))
            .child(
                div()
                    .flex()
                    .items_end()
                    .h(px(metrics::TINY_LINE_HEIGHT))
                    .min_w_0()
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .child(text),
            )
            .into_any_element()
    }
}
