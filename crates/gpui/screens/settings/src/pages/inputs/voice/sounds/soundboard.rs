use gpui::{AnyElement, App, FontWeight, IntoElement, ParentElement, Styled, Window, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Glyph, Icon, metrics};

use crate::common::{
    Ui, boxed, line, link, note, open_support, page_section, select, setting_label, slider_row,
    stack,
};

const SOUNDBOARD_MOST: u32 = 200;
const SOUNDBOARD_DEFAULT: u32 = 100;

pub(super) fn soundboard_section(ui: Ui<'_>) -> AnyElement {
    page_section(ui, tr("common.soundboard"), soundboard_rows(ui))
}

fn soundboard_rows(ui: Ui<'_>) -> Vec<AnyElement> {
    let volume = ui
        .handle
        .session()
        .read(ui.cx)
        .layout()
        .voice
        .sound_volume
        .map(u32::from)
        .unwrap_or(SOUNDBOARD_DEFAULT);
    let slider = slider_row(
        ui,
        tr("settings.soundboard.input_volume"),
        volume,
        SOUNDBOARD_MOST,
        on_volume(ui),
    );
    let about = line()
        .flex_wrap()
        .gap(px(metrics::SPACE_XXS))
        .child(note(
            ui,
            tr("settings.soundboard.control_how_loud_sounds_are_for_you_pers"),
        ))
        .child(link(
            ui,
            "soundboard-volume-learn",
            tr("settings.soundboard.learn_more_about_volume"),
            open_support,
        ));
    let entrance = stack()
        .child(
            div()
                .text_size(px(metrics::TITLE_TEXT_SIZE))
                .line_height(px(metrics::TITLE_LINE_HEIGHT))
                .font_weight(FontWeight::MEDIUM)
                .text_color(ui.ink(|theme| theme.text))
                .child(tr("settings.soundboard.entrance_sounds")),
        )
        .child(note(
            ui,
            tr("settings.soundboard.choose_a_soundboard_sound_to_play"),
        ))
        .child(link(
            ui,
            "soundboard-entrance-learn",
            tr("common.learn_more"),
            open_support,
        ));
    let server = stack()
        .child(setting_label(ui, tr("settings.soundboard.choose_a_server")))
        .child(select(
            ui,
            "soundboard-server",
            tr("settings.soundboard.all_servers"),
            Vec::new(),
        ));
    let sound = stack()
        .child(setting_label(ui, tr("settings.soundboard.choose_a_sound")))
        .child(
            boxed(ui, tr("settings.soundboard.none")).child(
                Glyph::new(Icon::Pencil)
                    .size(metrics::ICON_SMALL)
                    .color(ui.ink(|theme| theme.text)),
            ),
        );
    vec![
        slider,
        about.into_any_element(),
        entrance.into_any_element(),
        server.into_any_element(),
        sound.into_any_element(),
    ]
}

fn on_volume(ui: Ui<'_>) -> impl Fn(u32, bool, &mut Window, &mut App) + 'static {
    let session = ui.handle.session().clone();
    move |value, done, _, cx| {
        session.update(cx, |session, cx| {
            let stored = value as u8;
            session.layout_mut().voice.sound_volume = Some(stored);
            if done && !session.offline() {
                selixyyap_layout::store(session.root(), "sound_volume", stored);
            }
            cx.notify();
        });
    }
}
