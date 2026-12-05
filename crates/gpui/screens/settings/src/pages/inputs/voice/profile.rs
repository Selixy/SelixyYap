use gpui::{AnyElement, ElementId, IntoElement, ParentElement, SharedString, Styled, div, px};
use selixyyap_core::{i18n::tr, noise::Suppressor};
use selixyyap_layout::{InputMode, InputProfile};
use selixyyap_settings::SUPPRESSORS;

use crate::common::{Choice, Pick, Toggle, Ui, radio, select, setting_label, setting_row, stack};

const SELECT_WIDTH: f32 = 212.0;

pub(crate) fn profile_rows(ui: Ui<'_>) -> Vec<AnyElement> {
    let session = ui.handle.session();
    let voice = &session.read(ui.cx).layout().voice;
    let current_profile = voice.input_profile;
    let push = voice.input_mode == InputMode::PushToTalk;

    let profiles = [
        (
            InputProfile::VoiceIsolation,
            tr("settings.profile.voice_isolation"),
            tr("settings.profile.just_your_beautiful_voice_let_selixyyap"),
        ),
        (
            InputProfile::Studio,
            tr("settings.profile.studio"),
            tr("settings.profile.pure_audio_open_mic_with_no_processing"),
        ),
        (
            InputProfile::Custom,
            tr("settings.profile.custom"),
            tr("settings.profile.advanced_mode_give_me_all_the_buttons_an"),
        ),
    ];

    let mut profile_choices = Vec::new();
    for (prof, title, desc) in profiles {
        let is_chosen = current_profile == prof;
        let set_prof = ui.handle.modify(move |layout, root, _| {
            layout.voice.choose_profile(prof);
            layout.voice.apply();
            selixyyap_layout::store(root, "input_profile", prof);
        });

        let id = ElementId::Name(SharedString::from(format!("input-profile-{:?}", prof)));
        profile_choices.push(radio(
            ui,
            id,
            Choice {
                title: title.into(),
                about: Some(desc.into()),
                colour: None,
                chosen: is_chosen,
            },
            Some(set_prof),
        ));
    }

    let ptt_toggle = Toggle::new(tr("settings.profile.push_to_talk"), push).row(
        ui,
        "toggle-ptt",
        Some(ui.handle.modify(move |layout, root, _| {
            let mode = if push {
                InputMode::VoiceActivity
            } else {
                InputMode::PushToTalk
            };
            layout.voice.input_mode = mode;
            selixyyap_core::push_to_talk::set_on(mode == InputMode::PushToTalk);
            selixyyap_layout::store(root, "input_mode", mode);
        })),
    );

    let noise_suppressor = voice.noise_suppression;
    let suppressor_name = match noise_suppressor {
        Suppressor::DeepFilterNet => tr("common.deepfilternet"),
        Suppressor::RNNoise => tr("common.rnnoise"),
        Suppressor::Off => tr("common.none"),
    };

    let suppressor_picks: Vec<Pick> = SUPPRESSORS
        .iter()
        .map(|supp| {
            let s = *supp;
            let name = match s {
                Suppressor::DeepFilterNet => tr("common.deepfilternet"),
                Suppressor::RNNoise => tr("common.rnnoise"),
                Suppressor::Off => tr("common.none"),
            };
            Pick::new(
                name,
                ui.handle.modify(move |layout, root, _| {
                    layout.voice.noise_suppression = s;
                    selixyyap_core::noise::set(s);
                    selixyyap_layout::store(root, "noise_suppression", s);
                }),
            )
            .chosen(noise_suppressor == s)
        })
        .collect();

    let suppressor_select = select(ui, "noise-supp-select", suppressor_name, suppressor_picks);

    let level_voice = voice.level_voice.unwrap_or(true);
    let agc_toggle = Toggle::new(tr("settings.profile.automatic_gain_control"), level_voice)
        .about(tr(
            "settings.profile.automatically_adjust_microphone_volume_t",
        ))
        .row(
            ui,
            "toggle-agc",
            Some(ui.handle.modify(move |layout, root, _| {
                let cur = layout.voice.level_voice.unwrap_or(true);
                layout.voice.level_voice = Some(!cur);
                selixyyap_core::leveling::set_enabled(!cur);
                selixyyap_layout::store(root, "level_voice", !cur);
            })),
        );

    let dereverb = voice.reduce_room_echo;
    let dereverb_toggle = Toggle::new(tr("settings.profile.echo_cancellation"), dereverb).row(
        ui,
        "toggle-dereverb",
        Some(ui.handle.modify(move |layout, root, _| {
            let cur = layout.voice.reduce_room_echo;
            layout.voice.reduce_room_echo = !cur;
            selixyyap_core::noise::set_dereverb(!cur);
            selixyyap_layout::store(root, "reduce_room_echo", !cur);
        })),
    );

    let suppression = setting_row(
        ui,
        tr("settings.profile.noise_suppression"),
        Vec::new(),
        Some(
            div()
                .w(px(SELECT_WIDTH))
                .child(suppressor_select)
                .into_any_element(),
        ),
    );
    vec![
        stack()
            .child(setting_label(ui, tr("settings.profile.input_profile")))
            .children(profile_choices)
            .into_any_element(),
        suppression,
        dereverb_toggle,
        ptt_toggle,
        agc_toggle,
    ]
}
