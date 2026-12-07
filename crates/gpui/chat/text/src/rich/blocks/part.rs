use gpui::{
    AnyElement, App, ElementId, Font, FontWeight, Hsla, IntoElement, ParentElement, SharedString,
    Styled, Window, div, px,
};
use selixyyap_chat_core::ChatContext;
use selixyyap_gpui_kit::{MentionColors, Theme, code_family, color, mention_colors, theme};
use selixyyap_markdown::{Part, Shape};

use super::{code::boxed, quote::quoted};
use crate::{
    Look,
    flow::{Bind, Composed, TAIL_SIZE, line},
    inline::Pen,
};

const HEADING_SCALES: [f32; 3] = [1.5, 1.25, 1.0];
const HEADING_LINE: f32 = 1.375;
const SUBTEXT_SCALE: f32 = 13.0 / 16.0;
const CODE_SCALE: f32 = 0.875;
const CODE_LINE: f32 = 18.0 / 14.0;
const JUMBO_SCALE: f32 = 2.2;

pub(crate) struct Page<'a> {
    ctx: &'a ChatContext,
    look: Look,
    jumbo: bool,
    theme: Theme,
    mention: MentionColors,
    font: Font,
    mono: Option<SharedString>,
}

impl<'a> Page<'a> {
    pub(crate) fn new(
        ctx: &'a ChatContext,
        look: Look,
        jumbo: bool,
        window: &Window,
        cx: &App,
    ) -> Self {
        Self {
            ctx,
            look,
            jumbo,
            theme: theme(cx),
            mention: mention_colors(cx),
            font: window.text_style().font(),
            mono: code_family(window),
        }
    }

    fn pen(&self, part: &Part) -> (Pen, f32) {
        let ratio = self.look.line_height / self.look.size;
        let (scale, ratio, ink) = match part.shape {
            Shape::Heading(level) => {
                let level = usize::from(level.clamp(1, 3)) - 1;
                (HEADING_SCALES[level], HEADING_LINE, color(self.theme.text))
            }
            Shape::Subtext => (SUBTEXT_SCALE, ratio, color(self.theme.muted)),
            Shape::Code => (CODE_SCALE, CODE_LINE, color(self.theme.text)),
            Shape::Text if part.quoted => (1.0, ratio, color(self.theme.secondary)),
            Shape::Text if self.jumbo => (JUMBO_SCALE, ratio, self.look.ink),
            Shape::Text => (1.0, ratio, self.look.ink),
        };
        let mut font = self.font.clone();
        if matches!(part.shape, Shape::Heading(_)) {
            font.weight = FontWeight::BOLD;
        }
        let pen = Pen {
            font,
            mono: self.mono.clone(),
            size: self.look.size * scale,
            ink,
            theme: self.theme,
            mention: self.mention,
        };
        let height = (pen.size * ratio).round();
        (pen, height)
    }
}

pub(crate) fn block(
    page: &Page<'_>,
    id: ElementId,
    part: &Part,
    (tail, bind): (Option<&(SharedString, Hsla)>, Option<Bind>),
    window: &Window,
) -> AnyElement {
    let (pen, height) = page.pen(part);
    let mut composed = Composed::of(part, &pen, page.ctx, window);
    if let Some((text, ink)) = tail {
        composed.push_tail(text.clone(), *ink, &pen, window);
    }
    let text = div()
        .w_full()
        .min_w_0()
        .text_size(px(pen.size))
        .line_height(px(height))
        .text_color(pen.ink)
        .child(line(id.clone(), composed, page.ctx.clone(), bind));
    let shown = match part.shape {
        Shape::Code => boxed(text, &pen, (&id, part.plain())).into_any_element(),
        _ => text.into_any_element(),
    };
    let shown = match part.quoted {
        true => quoted(shown, part, &page.theme).into_any_element(),
        false => shown,
    };
    div()
        .w_full()
        .pt(px(part.margin))
        .child(shown)
        .into_any_element()
}

pub(crate) fn lone_tail(text: SharedString, ink: Hsla) -> impl IntoElement {
    div().text_size(px(TAIL_SIZE)).text_color(ink).child(text)
}
