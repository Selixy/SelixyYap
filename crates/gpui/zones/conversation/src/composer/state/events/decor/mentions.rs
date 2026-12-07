use gpui::{Context, Entity, FontWeight, Hsla, rgb};
use selixyyap_core::mention;
use selixyyap_gpui_kit::{TextInput, TextSpan, color, spoiler_color, theme};
use selixyyap_markdown::{Class, Ground};

use super::styles::formatted;
use crate::composer::Composer;

impl Composer {
    pub(in crate::composer::state) fn decorate(
        &mut self,
        input: Entity<TextInput>,
        cx: &mut Context<'_, Self>,
    ) {
        let state = self.session.read(cx).state();
        let text = input.read(cx).text();
        if self.decorated.0 == state.selected && self.decorated.1 == text {
            return;
        }
        self.decorated = (state.selected.clone(), text.to_owned());
        let theme = theme(cx);
        let mut spans = formatted(text, &theme, spoiler_color(false, cx));
        let marks = if text.contains(['@', '#']) {
            mention::marks(text, &state.mention_candidates())
        } else {
            Vec::new()
        };
        let spec = Class::Mention.spec();
        let link = color(theme.link);
        spans.extend(marks.into_iter().map(|(range, role)| {
            let ink: Hsla = role.map_or(link, |role| rgb(role).into());
            let ground = match spec.ground {
                Ground::Tint(alpha) => Some(Hsla { a: alpha, ..ink }),
                _ => None,
            };
            TextSpan {
                range,
                ink: Some(ink),
                ground,
                radius: spec.radius,
                pad: spec.pad_x,
                weight: Some(FontWeight::MEDIUM),
                ..TextSpan::default()
            }
        }));
        input.update(cx, |input, cx| input.set_spans(spans, cx));
    }
}
