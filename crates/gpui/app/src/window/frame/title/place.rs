use gpui::{
    AnyElement, App, FontWeight, Hsla, IntoElement, ParentElement, SharedString, Styled, div, px,
};
use selixyyap_chat::ChatContext;
use selixyyap_core::{
    application::{AppState, DmScreen, Navigation},
    i18n::tr,
};
use selixyyap_dialogs::dm_screen;
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, theme};
use selixyyap_gpui_nav::server_icon;

pub(super) enum Place {
    Friends,
    Messages,
    Server {
        name: SharedString,
        icon: Option<String>,
    },
}

impl Place {
    pub(super) fn of(state: &AppState) -> Self {
        let server = match &state.navigation {
            Navigation::DirectMessages => None,
            Navigation::Server(id) => state.servers.iter().find(|known| &known.id == id),
        };
        match server {
            Some(server) => Self::Server {
                name: server.name.clone().into(),
                icon: server.icon.clone(),
            },
            None if dm_screen(state) == Some(DmScreen::Contacts) => Self::Friends,
            None => Self::Messages,
        }
    }

    pub(super) fn label(self, chat: &ChatContext, active: bool, cx: &App) -> impl IntoElement {
        let colors = theme(cx);
        let ink = color(if active { colors.text } else { colors.muted });
        let (icon, name) = match self {
            Self::Friends => (
                glyph(Icon::Friends, ink),
                tr("profile.look.friends").into(),
            ),
            Self::Messages => (
                glyph(Icon::Logo, ink),
                tr("common.direct_messages_2").into(),
            ),
            Self::Server { name, icon } => (
                server_icon(
                    icon.as_deref(),
                    &name,
                    metrics::TITLE_BAR_GUILD_ICON,
                    metrics::TITLE_BAR_GUILD_RADIUS,
                    chat,
                    cx,
                ),
                name,
            ),
        };
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(metrics::SPACE_XS))
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .line_height(px(metrics::SMALL_LINE_HEIGHT))
            .font_weight(FontWeight::MEDIUM)
            .text_color(ink)
            .child(icon)
            .child(div().truncate().child(name))
    }
}

pub(super) fn window_title(state: &AppState) -> String {
    let room = state.selected_room();
    match (Place::of(state), room) {
        (Place::Server { name, .. }, Some(room)) => format!("#{} | {name}", room.name),
        (Place::Server { name, .. }, None) => name.to_string(),
        (_, Some(room)) if room.direct => format!("@{}", room.name),
        (Place::Friends, _) => tr("profile.look.friends").to_string(),
        _ => tr("common.direct_messages_2").to_string(),
    }
}

fn glyph(icon: Icon, ink: Hsla) -> AnyElement {
    Glyph::new(icon)
        .size(metrics::TITLE_BAR_ICON)
        .color(ink)
        .into_any_element()
}
