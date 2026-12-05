use gpui::{
    AnyElement, Div, Entity, FontWeight, ParentElement, SharedString, Styled, div,
    prelude::FluentBuilder, px,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{TextInput, auth_box, metrics, rgb_color};

use crate::common::text;

pub(crate) struct Field<'a> {
    pub(crate) label: SharedString,
    pub(crate) error: Option<&'a str>,
    pub(crate) input: &'a Entity<TextInput>,
    pub(crate) height: f32,
    pub(crate) accessory: Option<AnyElement>,
}

impl Field<'_> {
    pub(crate) fn render(self) -> Div {
        let label = div()
            .flex()
            .gap(px(metrics::SPACE_XXS))
            .child(
                text(
                    self.label,
                    metrics::TEXT_SIZE,
                    auth_box::BODY_LINE,
                    auth_box::TITLE,
                )
                .font_weight(FontWeight::MEDIUM),
            )
            .child(text(
                "*",
                metrics::TEXT_SIZE,
                auth_box::BODY_LINE,
                auth_box::CRITICAL,
            ));
        let error = self.error.map(|message| match message {
            "" => tr("signin.field_required").into(),
            message => SharedString::from(message.to_owned()),
        });
        let border = match error {
            Some(_) => rgb_color(auth_box::CRITICAL),
            None => rgb_color(auth_box::FIELD_BORDER).opacity(auth_box::FIELD_BORDER_ALPHA),
        };
        let boxed = div()
            .flex()
            .items_center()
            .h(px(self.height))
            .pl(px(metrics::SPACE_SM))
            .pr(px(metrics::SPACE_XXS))
            .rounded(px(metrics::RADIUS_SM))
            .border(px(metrics::BORDER))
            .border_color(border)
            .bg(rgb_color(auth_box::FIELD).opacity(auth_box::FIELD_ALPHA))
            .text_size(px(metrics::TEXT_SIZE))
            .text_color(rgb_color(auth_box::BODY))
            .child(div().flex_1().min_w_0().child(self.input.clone()))
            .children(self.accessory);
        div()
            .flex()
            .flex_col()
            .gap(px(auth_box::FIELD_LABEL_GAP))
            .child(label)
            .child(boxed)
            .when_some(error, |field, error| {
                field.child(text(
                    error,
                    metrics::SMALL_TEXT_SIZE,
                    metrics::SMALL_LINE_HEIGHT,
                    auth_box::CRITICAL,
                ))
            })
    }
}
