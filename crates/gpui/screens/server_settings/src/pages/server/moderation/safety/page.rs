use gpui::{
    AnyElement, FontWeight, HighlightStyle, IntoElement, ParentElement, SharedString, Styled,
    StyledText, div, px,
};
use selixyyap_core::{
    application::{SafetyChoice, SafetyPage, ServerSettings},
    i18n::tr,
};
use selixyyap_gpui_kit::{Separator, metrics};
use selixyyap_server_settings::{FILTERS, LEVELS};

use super::{
    mfa::mfa,
    scale::{SafetyScale, scale},
};
use crate::common::{Ui, group, heading, note, page, stack, title};

fn about(ui: Ui<'_>, words: SharedString, community: bool) -> AnyElement {
    let tail = words.rfind(". ").map(|end| end + 2).filter(|_| !community);
    let Some(start) = tail else {
        return note(ui, words).into_any_element();
    };
    let bold = HighlightStyle {
        font_weight: Some(FontWeight::SEMIBOLD),
        color: Some(ui.ink(|theme| theme.text)),
        ..Default::default()
    };
    let marks = vec![(start..words.len(), bold)];
    div()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .text_color(ui.ink(|theme| theme.secondary))
        .child(StyledText::new(words).with_highlights(marks))
        .into_any_element()
}

fn verification(ui: Ui<'_>, page_: &SafetyPage, levels: impl IntoElement) -> AnyElement {
    let words = if page_.community() {
        tr("server_settings.moderation.members_of_the_server_must_meet_the_foll_2")
    } else {
        tr("server_settings.moderation.members_of_the_server_must_meet_the_foll")
    };
    stack()
        .gap(px(metrics::SPACE_XXS))
        .child(heading(ui, tr("server_settings.moderation.verification_level")))
        .child(about(ui, words.into(), page_.community()))
        .child(div().pt(px(metrics::SPACE_XXS)).child(levels))
        .into_any_element()
}

pub(crate) fn safety_page(ui: Ui<'_>, core: &ServerSettings, page_: &SafetyPage) -> AnyElement {
    let ready = !core.saving;
    let levels = scale(
        ui,
        SafetyScale::Verification,
        &LEVELS,
        page_.verification(),
        |value| page_.offers_verification(value),
        ready,
        SafetyChoice::Verification,
    );
    let filters = scale(
        ui,
        SafetyScale::Filters,
        &FILTERS,
        page_.content_filter(),
        |value| page_.offers_filter(value),
        ready,
        SafetyChoice::ContentFilter,
    );
    let sections = stack()
        .gap(px(metrics::SPACE_LG))
        .child(verification(ui, page_, levels))
        .child(Separator::horizontal())
        .child(mfa(ui, core, page_))
        .child(Separator::horizontal())
        .child(group(
            ui,
            tr("server_settings.moderation.sensitive_content_filters"),
            Some(tr("server_settings.moderation.choose_if_server_members_can_share_image").into()),
            filters,
        ));
    page()
        .child(title(ui, tr("common.safety_setup")))
        .child(sections)
        .into_any_element()
}
