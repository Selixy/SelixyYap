use gpui::{FontWeight, Hsla};
use selixyyap_gpui_kit::{TextSpan, Theme, code_ground_color, color, metrics};

use super::scan::{Marked, scan};

pub(super) fn formatted(text: &str, theme: &Theme, spoiler: Hsla) -> Vec<TextSpan> {
    let mut spans = Vec::new();
    for Marked { fence, whole } in scan(text) {
        let inner = whole.start + fence.len()..whole.end - fence.len();
        let mut body = TextSpan {
            range: inner.clone(),
            ..TextSpan::default()
        };
        match fence {
            "**" => body.weight = Some(FontWeight::BOLD),
            "*" | "_" => body.italic = true,
            "__" => body.underline = true,
            "~~" => body.strike = true,
            "||" => body.ground = Some(spoiler),
            _ => {
                body.range = whole.clone();
                body.code = true;
                body.ground = Some(code_ground_color(theme));
            }
        }
        body.radius = metrics::RADIUS_XS;
        spans.push(body);
        let weight = match fence {
            "||" | "~~" | "__" => FontWeight::NORMAL,
            _ => FontWeight::SEMIBOLD,
        };
        for range in [whole.start..inner.start, inner.end..whole.end] {
            spans.push(TextSpan {
                range,
                ink: Some(color(theme.muted)),
                weight: Some(weight),
                ..TextSpan::default()
            });
        }
    }
    spans
}
