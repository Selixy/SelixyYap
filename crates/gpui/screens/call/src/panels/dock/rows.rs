use gpui::{
    AnyElement, App, Entity, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div, px,
};
use selixyyap_call::{channel_words, connection_words, sharing_words, voice_ready};
use selixyyap_core::{
    application::Action,
    i18n::tr,
    voice::{Command, Phase, Quality},
};
use selixyyap_gpui_kit::{ButtonSize, Glyph, Icon, IconButton, Theme, color, metrics, theme};
use selixyyap_gpui_session::Session;

use crate::common::{command, dispatch};

pub(super) const ROW: f32 = 40.0;

fn signal(state: &selixyyap_core::voice::State, colors: &Theme) -> (Icon, Hsla) {
    if state.link.is_none() || !voice_ready(state) {
        let tone = match state.phase {
            Phase::Connected => colors.live,
            Phase::Disconnected => colors.danger,
            _ => colors.accent,
        };
        return (Icon::Volume2, color(tone));
    }
    let (icon, tone) = match state.link_quality {
        Quality::Bad => (Icon::SignalLow, colors.danger),
        Quality::Average => (Icon::SignalMedium, colors.accent),
        Quality::Fine => (Icon::SignalHigh, colors.live),
        Quality::Unknown => (Icon::SignalHigh, colors.muted),
    };
    (icon, color(tone))
}

pub(super) fn words(
    title: impl Into<SharedString>,
    tone: Hsla,
    line: impl IntoElement,
    cx: &App,
) -> gpui::Div {
    let title = div()
        .truncate()
        .font_weight(FontWeight::BOLD)
        .text_color(tone)
        .child(title.into());
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .child(title)
        .child(
            div()
                .text_size(px(metrics::TIME_TEXT_SIZE))
                .text_color(color(theme(cx).muted))
                .child(line),
        )
}

pub(super) fn head(session: &Entity<Session>, elapsed: Option<String>, cx: &App) -> gpui::Div {
    let state = session.read(cx).state();
    let (icon, tone) = signal(&state.voice, &theme(cx));
    let status = match elapsed {
        Some(elapsed) => format!("{} {elapsed}", connection_words(state)),
        None => connection_words(state).to_owned(),
    };
    let lit = color(theme(cx).text);
    let open = session.clone();
    let channel = state.voice.active().then(|| {
        div()
            .id("call-dock-channel")
            .truncate()
            .cursor_pointer()
            .hover(move |style| style.text_color(lit))
            .child(channel_words(state))
            .on_click(move |_, _, cx| dispatch(&open, Action::GoToCall, cx))
    });
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .h(px(ROW))
        .child(Glyph::new(icon).size(metrics::ICON_MEDIUM).color(tone))
        .child(words(status, tone, div().children(channel), cx))
}

pub(super) fn sharing(session: &Entity<Session>, cx: &App) -> Option<AnyElement> {
    let voice = &session.read(cx).state().voice;
    voice.sharing.as_ref()?;
    let tone = color(theme(cx).text);
    let session_stop = session.clone();
    let stop = IconButton::new("call-dock-stop", Icon::ScreenShareOff)
        .size(ButtonSize::Sm)
        .tooltip(tr("common.stop_sharing"))
        .on_click(move |_, _, cx| command(&session_stop, Command::StopLive, cx));
    let said = div().truncate().child(sharing_words(voice));
    let row = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .h(px(ROW))
        .child(words(tr("common.your_screen"), tone, said, cx))
        .child(stop);
    Some(row.into_any_element())
}
