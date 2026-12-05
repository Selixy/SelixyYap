use std::sync::Arc;

use gpui::{
    AnyElement, Div, FontWeight, Hsla, InteractiveElement, IntoElement, ObjectFit, ParentElement,
    RenderImage, SharedString, StatefulInteractiveElement, Styled, StyledImage, black, div, img,
    px, white,
};
use selixyyap_core::{i18n, i18n::tr, voice::State};
use selixyyap_gpui_kit::{Glyph, Icon, Tooltip, metrics};

const GLASS: f32 = 0.6;
const PILL: f32 = 24.0;

pub(super) fn pill(ground: Option<Hsla>) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(metrics::SPACE_XXS))
        .h(px(PILL))
        .px(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_SM))
        .bg(ground.unwrap_or_else(|| black().opacity(GLASS)))
        .text_color(white())
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .font_weight(FontWeight::BOLD)
}

pub(super) fn picture(image: Arc<RenderImage>) -> AnyElement {
    img(image)
        .size_full()
        .object_fit(ObjectFit::Contain)
        .into_any_element()
}

pub(super) fn chip(marks: Vec<(Icon, Hsla)>, name: &str, live: Option<Hsla>) -> Div {
    let marks = marks
        .into_iter()
        .map(|(icon, ink)| Glyph::new(icon).size(metrics::ICON_SMALL).color(ink));
    let live = live.map(|ground| {
        pill(Some(ground)).child(SharedString::from(tr("call.layout.live").to_uppercase()))
    });
    pill(None)
        .max_w_full()
        .children(marks)
        .child(div().min_w_0().truncate().child(name.to_owned()))
        .children(live)
}

pub(super) fn viewers(voice: &State, ids: &[String], streamer: Option<&str>) -> Option<AnyElement> {
    let names: Vec<&str> = voice
        .participants
        .iter()
        .filter(|person| Some(person.id.as_str()) != streamer && ids.contains(&person.id))
        .map(|person| person.user.as_str())
        .collect();
    if names.is_empty() {
        return None;
    }
    let said = i18n::fill(tr("call.watching"), &[&names.join(", ")]);
    let eye = Glyph::new(Icon::Eye)
        .size(metrics::ICON_SMALL)
        .color(white());
    let shown = pill(None)
        .id("call-viewers")
        .child(eye)
        .child(names.len().to_string())
        .tooltip(Tooltip::text(said));
    Some(shown.into_any_element())
}
