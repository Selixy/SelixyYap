use gpui::{
    AnyElement, App, FontWeight, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_core::selixyyap_discord::activity::Kind;
use selixyyap_gpui_kit::{Glyph, Icon, Tooltip, color, metrics, theme};

use super::{
    mark::voice_mark,
    model::{PLAYING, StatusLine, glyph, parts},
};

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
            (None, Some(place)) => Some(voice_mark(self.id, &place, window, cx)),
            (None, None) => None,
        };
        let bullet = subline.bullet || (with_voice && !words.is_empty());
        let ink = color(theme(cx).muted);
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
                    .child(words),
            )
            .into_any_element()
    }
}
