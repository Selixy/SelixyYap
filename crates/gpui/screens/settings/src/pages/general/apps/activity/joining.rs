use gpui::{
    AnyElement, FontWeight, HighlightStyle, IntoElement, ParentElement, SharedString, Styled,
    StyledText, px,
};
use selixyyap_core::{
    application::Action,
    i18n::tr,
    selixyyap_discord::{party::Joiner, privacy::Change},
};

use crate::common::{ROW_PAD, Toggle, Ui, note_box, page_section_about};

fn toggle(
    ui: Ui<'_>,
    joiner: Joiner,
    (id, title, about): (&'static str, &'static str, &'static str),
) -> AnyElement {
    let state = ui.handle.session().read(ui.cx).state();
    let on = state.discord_privacy.party_allowed(joiner);
    let press = ui
        .handle
        .send(move || Action::ChangePrivacy(Change::PartyJoin(joiner, !on)));
    Toggle::new(tr(title), on)
        .about(tr(about))
        .row(ui, id, Some(press))
}

fn footnote(ui: Ui<'_>) -> AnyElement {
    let words = SharedString::from(tr("settings.activity.per_server_controls"));
    let phrase = tr("settings.activity.privacy_settings");
    let strong = HighlightStyle {
        font_weight: Some(FontWeight::SEMIBOLD),
        ..Default::default()
    };
    let marks = words
        .find(phrase)
        .map(|start| (start..start + phrase.len(), strong));
    note_box(ui)
        .pt(px(ROW_PAD))
        .child(StyledText::new(words).with_highlights(marks))
        .into_any_element()
}

pub(super) fn joining_section(ui: Ui<'_>) -> AnyElement {
    let rows = vec![
        toggle(
            ui,
            Joiner::Friends,
            (
                "join-friends",
                "settings.activity.allow_friends_to_join",
                "settings.activity.allow_friends_to_join_about",
            ),
        ),
        toggle(
            ui,
            Joiner::VoiceChannel,
            (
                "join-voice",
                "settings.activity.allow_voice_to_join",
                "settings.activity.allow_voice_to_join_about",
            ),
        ),
        footnote(ui),
    ];
    page_section_about(
        ui,
        tr("settings.activity.activity_joining"),
        tr("settings.activity.activity_joining_about"),
        rows,
    )
}
