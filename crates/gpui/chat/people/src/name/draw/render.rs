use gpui::{
    AnimationExt, App, Div, ElementId, Entity, FontWeight, Hsla, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled, StyledText,
    Window, div, prelude::FluentBuilder, px, relative,
};
use selixyyap_core::chat::NameStyle;
use selixyyap_gpui_kit::{RichText, color, metrics, rgb_color, theme};

use super::{
    gummy::{Face, squished},
    layers::{Layer, front, layers, lift},
    letters::letters,
};
use crate::{
    Name,
    common::opens_person,
    name::{
        fonts::{name_face, shown},
        motion::{Track, animation, track, watch},
    },
};

const GUMMY: u8 = 8;
const GROUP: &str = "person-name";
const LINE_RATIO: f32 = metrics::LINE_HEIGHT / metrics::TEXT_SIZE;

#[derive(IntoElement)]
struct Drawn {
    text: SharedString,
    style: Option<NameStyle>,
    main: Hsla,
    size: f32,
    time: f32,
    face: (Option<SharedString>, FontWeight),
    inherit: bool,
}

fn copy(text: SharedString, layer: Layer) -> Div {
    div()
        .absolute()
        .left(px(layer.x))
        .top(px(layer.y))
        .w_full()
        .truncate()
        .text_color(layer.fill)
        .child(text)
}

impl RenderOnce for Drawn {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let Self {
            text,
            style,
            main,
            size,
            time,
            face: (family, weight),
            inherit,
        } = self;
        let effect = style.map_or(0, |style| style.effect);
        let under = layers(effect, main, size, time);
        let line = div()
            .relative()
            .top(px(lift(effect, size, time)))
            .truncate()
            .when(!inherit || style.is_some(), |line| {
                line.text_color(front(effect, main, time))
            });
        let fills = style.and_then(|style| letters(style, &text, time));
        let face = Face {
            family,
            weight,
            size,
        };
        let squish = fills
            .as_deref()
            .filter(|_| effect == GUMMY && time > 0.0)
            .and_then(|fills| squished(&text, fills, (&face, time), window));
        let line = match (squish, fills) {
            (Some(squish), _) => line.child(squish),
            (None, Some(letters)) => {
                line.child(StyledText::new(text.clone()).with_highlights(letters))
            }
            (None, None) => {
                line.child(RichText::new(text.clone()).side(size * metrics::EMOJI_TEXT_SCALE))
            }
        };
        div()
            .relative()
            .min_w_0()
            .children(under.into_iter().map(|layer| copy(text.clone(), layer)))
            .child(line)
    }
}

fn underline(fill: Hsla) -> Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h(px(metrics::BORDER))
        .bg(fill)
        .invisible()
        .group_hover(GROUP, |hovered| hovered.visible())
}

struct Playing {
    shown: bool,
    plays: u64,
    animated: bool,
    looped: bool,
}

fn playing(name: &Name, state: &Entity<Track>, window: &mut Window, cx: &mut App) -> Playing {
    let hovered = state.read(cx).hovered(name.hovered);
    let plays = state.update(cx, |state, _| state.plays(hovered));
    let shown = hovered || name.ctx.always_moving;
    Playing {
        shown,
        plays,
        animated: shown && !name.ctx.reduced_motion && window.is_window_active(),
        looped: name.looped && hovered,
    }
}

impl RenderOnce for Name {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = self.size.unwrap_or(metrics::TEXT_SIZE);
        let decoration = self.style.map(|style| style.under_role(self.color));
        let face = decoration.and_then(|style| name_face(style.font, cx));
        let text = face.map_or_else(|| self.text.clone(), |face| shown(face, &self.text));
        let state = track(&self.id, window, cx);
        let play = playing(&self, &state, window, cx);
        let style = decoration
            .filter(|style| (self.effect || play.shown) && !style.colors().is_empty());
        let own = self.color.or(self.base).map_or_else(|| color(theme(cx).text), rgb_color);
        let main = style
            .and_then(|style| style.colors().first().copied())
            .map_or(own, rgb_color);
        let drawn = Drawn {
            text,
            style,
            main,
            size,
            time: 0.0,
            face: (face.map(|face| face.family.into()), self.weight),
            inherit: self.inherit,
        };
        let timing = style
            .filter(|_| play.animated)
            .and_then(|style| animation(style.effect, play.looped));
        let body = match timing {
            Some(timing) => drawn
                .with_animation(
                    ElementId::NamedInteger("name-play".into(), play.plays),
                    timing,
                    |mut drawn, time| {
                        drawn.time = time;
                        drawn
                    },
                )
                .into_any_element(),
            None => drawn.into_any_element(),
        };
        let line_height = self
            .line
            .map_or(relative(LINE_RATIO), |height| px(height).into());
        let hover = state.clone();
        let mut root = div()
            .id(self.id)
            .group(GROUP)
            .relative()
            .min_w_0()
            .text_size(px(size))
            .line_height(line_height)
            .font_weight(self.weight)
            .on_hover(move |on, _, cx| {
                hover.update(cx, |state, cx| {
                    if state.hover(*on) {
                        cx.notify();
                    }
                });
            })
            .child(body)
            .children(self.zone.map(|zone| watch(zone, state.clone())));
        if let Some(face) = face {
            root = root.font_family(face.family);
        }
        if let Some(user) = self.user {
            root = opens_person(root.child(underline(main)), self.ctx, user);
        }
        div().flex().min_w_0().child(root)
    }
}
