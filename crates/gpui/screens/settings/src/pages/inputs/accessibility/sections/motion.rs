use gpui::{AnyElement, ClickEvent, IntoElement, ParentElement, Styled, Window, App, px};
use selixyyap_core::{application::Action, i18n::tr, selixyyap_discord::display_settings::Edit};
use selixyyap_gpui_kit::metrics;
use selixyyap_layout::Animate;

use crate::common::{Choice, Toggle, Ui, page_section, radio, stack};
use crate::pages::inputs::accessibility::widgets::{Mark, field_row, scale, switch_row};

fn display(
    ui: Ui<'_>,
    edit: Edit,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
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
    field_row(
        ui,
        tr("settings.messages.play_sticker_animations"),
        tr("settings.messages.on_desktop_stickers_animate_when_you_sel"),
        stack()
            .gap(px(metrics::SPACE_SM))
            .children(options)
            .into_any_element(),
    )
}

fn durations() -> Vec<Mark> {
    [3, 5, 10, 15, 20]
        .into_iter()
        .map(|seconds| {
            let share = (seconds as f32 - 3.0) / 17.0;
            let mark = Mark::at(format!("{seconds}\u{a0}s"), share);
            if seconds == 3 { mark.current() } else { mark }
        })
        .collect()
}

pub(crate) fn motion_section(ui: Ui<'_>) -> AnyElement {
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
        switch_row(
            ui,
            "accessibility-sync-system",
            tr("settings.messages.sync_with_computer_settings"),
            None,
            true,
        ),
        field_row(
            ui,
            tr("settings.messages.minimum_notification_duration"),
            tr("settings.messages.keeps_pop_up_notifications_on_screen_for"),
            scale(ui, durations(), 0.0),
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
