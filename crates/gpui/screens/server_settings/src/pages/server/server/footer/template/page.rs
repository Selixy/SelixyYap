use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, px};
use selixyyap_core::{
    application::{Action, ServerSettings, TemplateInput, TemplatePage},
    i18n::tr,
};
use selixyyap_gpui_kit::{Button, Separator, danger_text_color, metrics};

use super::{
    existing::existing,
    fields::{ABOUT, TITLE},
    rules::rules,
};
use crate::common::{Ui, entry, stack, title};

fn field(
    ui: Ui<'_>,
    words: &'static str,
    required: bool,
    (key, shown): (&'static str, &str),
) -> AnyElement {
    let star = required.then(|| div().text_color(danger_text_color(ui.cx)).child("*"));
    stack()
        .child(
            div()
                .flex()
                .gap(px(metrics::SPACE_XXS))
                .text_size(px(metrics::TEXT_SIZE))
                .line_height(px(metrics::TEMPLATE_ROW_ICON))
                .font_weight(FontWeight::MEDIUM)
                .text_color(ui.ink(|theme| theme.text))
                .child(words)
                .children(star),
        )
        .child(entry(ui, (key, ""), shown, true))
        .into_any_element()
}

fn generate(ui: Ui<'_>, page: &TemplatePage) -> AnyElement {
    let press = ui
        .handle
        .send(|| Action::ServerTemplate(TemplateInput::Generate));
    let button = Button::new(
        "template-generate",
        SharedString::from(tr("server_settings.template.generate")),
    )
    .disabled(!page.named() || page.busy)
    .on_click(press);
    div().flex().child(button).into_any_element()
}

fn about(ui: Ui<'_>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(metrics::TEMPLATE_PARAGRAPH_GAP))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .text_color(ui.ink(|theme| theme.text))
        .child(tr("server_settings.template.intro"))
        .child(tr("server_settings.template.intro_link"))
        .into_any_element()
}

pub(crate) fn template_page(ui: Ui<'_>, _: &ServerSettings, page: &TemplatePage) -> AnyElement {
    let form = stack()
        .gap(px(metrics::TEMPLATE_SECTION_GAP))
        .child(field(
            ui,
            tr("server_settings.template.name"),
            true,
            (TITLE, &page.name),
        ))
        .child(field(
            ui,
            tr("server_settings.template.about"),
            false,
            (ABOUT, &page.description),
        ))
        .child(match &page.template {
            Some(known) => existing(ui, known, page.busy),
            None => generate(ui, page),
        });
    stack()
        .gap(px(metrics::TEMPLATE_SECTION_GAP))
        .child(
            stack()
                .gap_0()
                .child(
                    title(ui, tr("server_settings.template.title"))
                        .font_weight(FontWeight::SEMIBOLD),
                )
                .child(about(ui)),
        )
        .child(rules(ui))
        .child(Separator::horizontal().subtle())
        .child(form)
        .into_any_element()
}
