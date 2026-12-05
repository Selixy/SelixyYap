use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_core::application::OptionDraft;
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, theme};

use crate::composer::suggest::Suggest;

const PILL: f32 = 26.0;

fn pill(
    index: usize,
    option: &OptionDraft,
    error: Option<String>,
    focused: bool,
    cx: &Context<'_, Suggest>,
) -> AnyElement {
    let theme = theme(cx);
    let value = option.shown();
    let edge = match (&error, focused) {
        (Some(_), _) => theme.danger,
        (None, true) => theme.accent,
        (None, false) => theme.line,
    };
    let ground = if focused { theme.active } else { theme.raised };
    let faint = !option.required && value.is_empty() && !focused;
    let file = option.is_attachment();
    let glyph = file.then(|| {
        Glyph::new(Icon::File)
            .size(metrics::ICON_SMALL)
            .color(color(theme.muted))
    });
    let name = div()
        .text_color(color(theme.muted))
        .child(format!("{}:", option.name));
    let click = cx.listener(move |suggest, _, _, cx| {
        if file {
            suggest.pick_file(index, cx);
        } else {
            suggest.focus_option(index, cx);
        }
    });
    let opacity = if faint { metrics::MUTED_OPACITY } else { 1.0 };
    div()
        .id(("command-option", index))
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .h(px(PILL))
        .px(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_XS))
        .border_1()
        .border_color(color(edge))
        .bg(color(ground))
        .opacity(opacity)
        .cursor_pointer()
        .children(glyph)
        .child(name)
        .child(div().text_color(color(theme.text)).child(value))
        .children(error.map(|error| div().text_color(color(theme.danger)).child(error)))
        .on_click(click)
        .into_any_element()
}

impl Suggest {
    pub(in crate::composer) fn pills(&self, cx: &Context<'_, Self>) -> Option<AnyElement> {
        let session = self.session.clone();
        let state = session.read(cx).state();
        let command = state.command_draft().filter(|_| !self.editing)?;
        let theme = theme(cx);
        let name = div()
            .flex()
            .items_center()
            .h(px(PILL))
            .px(px(metrics::SPACE_XS))
            .rounded(px(metrics::RADIUS_XS))
            .bg(color(theme.accent_soft))
            .text_color(color(theme.accent))
            .child(format!("/{}", command.name));
        let errors = state.option_errors(command);
        let pills: Vec<AnyElement> = command
            .options
            .iter()
            .zip(errors)
            .enumerate()
            .map(|(index, (option, error))| {
                pill(index, option, error, index == command.focused, cx)
            })
            .collect();
        let shown = div()
            .flex()
            .flex_wrap()
            .gap(px(metrics::SPACE_XXS))
            .px(px(metrics::SPACE_XS))
            .pt(px(metrics::SPACE_XS))
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .child(name)
            .children(pills);
        Some(shown.into_any_element())
    }
}
