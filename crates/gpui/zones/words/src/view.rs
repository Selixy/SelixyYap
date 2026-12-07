use gpui::{
    Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, Render, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_gpui_kit::{color, floating_surface, metrics, popout_shadow, theme};

use crate::WordBubble;

const TAB_HINT: &str = "Tab";

impl WordBubble {
    pub fn words(&self) -> &[String] {
        self.bubble.words()
    }

    pub fn named(&self) -> Option<String> {
        let languages = selixyyap_spell::languages();
        (languages.len() > 1).then(|| match self.bubble.language(&languages) {
            Some(code) => code.to_uppercase(),
            None => languages.join(" \u{b7} ").to_uppercase(),
        })
    }
}

fn row(index: usize, word: &str, lit: bool, cx: &Context<'_, WordBubble>) -> Stateful<Div> {
    let theme = theme(cx);
    let under = color(if lit { theme.active } else { theme.hover });
    let hint = div()
        .flex()
        .justify_end()
        .w(px(metrics::WORD_HINT_WIDTH))
        .text_size(px(metrics::WORD_HINT_TEXT_SIZE))
        .text_color(color(theme.muted))
        .children(lit.then_some(TAB_HINT));
    div()
        .id(("word", index))
        .debug_selector(|| format!("word-{index}"))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(metrics::SPACE_XS))
        .h(px(metrics::WORD_ROW_HEIGHT))
        .px(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_XS))
        .whitespace_nowrap()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .hover(move |row| row.bg(under))
        .on_click(cx.listener(move |bubble, _, _, cx| bubble.take(index, cx)))
        .child(word.to_owned())
        .child(hint)
}

impl Render for WordBubble {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        if self.bubble.words().is_empty() || (self.covered)(cx) {
            return div().into_any_element();
        }
        let theme = theme(cx);
        let named = self.named().map(|named| {
            div()
                .flex()
                .items_center()
                .h(px(metrics::WORD_LABEL_HEIGHT))
                .px(px(metrics::SPACE_XS))
                .text_size(px(metrics::FOOTNOTE_TEXT_SIZE))
                .font_weight(FontWeight::BOLD)
                .text_color(color(theme.muted))
                .child(named)
        });
        let lit = self.bubble.lit();
        let rows = self.bubble.words().iter().enumerate().map(|(index, word)| {
            let face = row(index, word, index == lit, cx);
            if index == lit {
                face.bg(color(theme.active))
            } else {
                face
            }
        });
        floating_surface(cx)
            .id("word-bubble")
            .occlude()
            .shadow(vec![popout_shadow()])
            .flex()
            .flex_col()
            .p(px(metrics::SPACE_XXS))
            .children(named)
            .children(rows)
            .into_any_element()
    }
}
