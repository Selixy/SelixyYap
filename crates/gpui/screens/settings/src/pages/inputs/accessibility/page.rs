use gpui::{AnyElement, ClickEvent, IntoElement, ParentElement, Styled, px};
use selixyyap_core::{application::Action, i18n::tr, selixyyap_discord::display_settings::Edit};
use selixyyap_gpui_kit::metrics;
use selixyyap_layout::Animate;

use crate::common::{Choice, Toggle, Ui, page_section, radio, setting_label, stack};

fn display(
    ui: Ui<'_>,
    edit: Edit,
) -> impl Fn(&ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static {
    ui.handle.send(move || Action::Display(edit))
}

fn stickers(ui: Ui<'_>, current: u8) -> AnyElement {
    let titles = [
        tr("settings.messages.always_animate"),
        tr("settings.messages.animate_on_interaction"),
        tr("settings.messages.never_animate"),
    ];
    let options = titles.into_iter().enumerate().map(|(index, title)| {
        radio(
            ui,
            ("sticker-animation", index),
            Choice {
                title: title.into(),
                about: None,
                colour: None,
                chosen: usize::from(current) == index,
            },
            Some(display(ui, Edit::AnimateStickers(index as u8))),
        )
    });
    stack()
        .gap(px(metrics::SPACE_SM))
        .child(setting_label(
            ui,
            tr("settings.messages.play_sticker_animations"),
        ))
        .children(options)
        .into_any_element()
}

fn motion(ui: Ui<'_>) -> AnyElement {
    let session = ui.handle.session();
    let reduced = session.read(ui.cx).layout().prefs.animate == Animate::Never;
    let shown = &session.read(ui.cx).state().discord_display;
    let (gifs, emoji) = (
        shown.gif_auto_play.unwrap_or(true),
        shown.animate_emoji.unwrap_or(true),
    );
    let sticker = shown.animate_stickers.unwrap_or(0).min(2);
    let animate = if reduced {
        Animate::Focused
    } else {
        Animate::Never
    };
    let rows = vec![
        Toggle::new(tr("settings.messages.enable_reduced_motion"), reduced)
            .about(tr(
                "settings.messages.reduce_the_amount_and_intensity_of_anima",
            ))
            .row(
                ui,
                "toggle-reduced-motion",
                Some(ui.handle.store("animate", animate, move |layout, _| {
                    layout.prefs.animate = animate;
                })),
            ),
        Toggle::new(
            tr("settings.messages.play_gifs_when_selixyyap_is_focused"),
            gifs,
        )
        .row(
            ui,
            "toggle-gif-autoplay",
            Some(display(ui, Edit::GifAutoPlay(!gifs))),
        ),
        Toggle::new(tr("settings.messages.play_animated_emoji"), emoji).row(
            ui,
            "toggle-animate-emoji",
            Some(display(ui, Edit::AnimateEmoji(!emoji))),
        ),
        stickers(ui, sticker),
    ];
    page_section(ui, tr("settings.messages.reduced_motion"), rows)
}

pub(crate) fn accessibility_sections(ui: Ui<'_>) -> Vec<AnyElement> {
    vec![motion(ui)]
}
