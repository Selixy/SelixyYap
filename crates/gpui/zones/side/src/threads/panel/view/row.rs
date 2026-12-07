use gpui::{AnyElement, AnyView, App, Div, Entity, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_chat::{ChatContext, Divider, Message};
use selixyyap_core::{
    application::{Action, AppState},
    i18n::{self, tr},
};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, Icon, color, metrics, theme};
use selixyyap_gpui_session::Session;

use crate::{
    found::{send, waiting},
    threads::panel::rows::{Edge, Row},
};

pub(super) fn start(state: &AppState, cx: &App) -> Div {
    let name = state.aside_room().map(|room| {
        div()
            .text_size(px(metrics::TITLE_TEXT_SIZE))
            .line_height(px(metrics::TITLE_LINE_HEIGHT))
            .font_weight(FontWeight::BOLD)
            .child(room.name.clone())
    });
    let owner = state
        .aside_room()
        .and_then(|room| room.thread_owner.as_ref())
        .map(|owner| {
            div()
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .text_color(color(theme(cx).secondary))
                .child(i18n::started_by(&owner.name))
        });
    div()
        .flex()
        .flex_col()
        .gap(px(metrics::SPACE_XXS))
        .w_full()
        .p(px(metrics::MESSAGE_MARGIN))
        .children(name)
        .children(owner)
        .child(
            div()
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .text_color(color(theme(cx).muted))
                .child(tr("common.this_is_the_start_of_the_thread")),
        )
}

fn edge(edge: Edge, session: &Entity<Session>, cx: &App) -> AnyElement {
    let (label, icon) = match edge {
        Edge::Start => return start(session.read(cx).state(), cx).into_any_element(),
        Edge::Loading => {
            let words = tr("timeline.view.loading_earlier_messages");
            return waiting(words, cx).into_any_element();
        }
        Edge::Failed => (
            tr("timeline.view.couldn_t_load_earlier_messages_retry"),
            Icon::TriangleAlert,
        ),
        Edge::More => (tr("timeline.view.earlier_messages"), Icon::History),
    };
    let earlier = send(session, || Action::AsideEarlier);
    let button = Button::new("thread-earlier", label)
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Sm)
        .icon(icon)
        .on_click(move |_, window, cx| earlier(window, cx));
    div()
        .flex()
        .justify_center()
        .w_full()
        .p(px(metrics::SPACE_XS))
        .child(button)
        .into_any_element()
}

pub(super) fn item(
    rows: &[Row],
    index: usize,
    chat: &ChatContext,
    session: &Entity<Session>,
    editor: Option<&AnyView>,
    cx: &App,
) -> AnyElement {
    let Some(row) = rows.get(index) else {
        return div().into_any_element();
    };
    let message = Message::new(row.message.clone(), chat.clone())
        .grouped(row.grouped)
        .fresh(row.fresh)
        .replying(row.replying)
        .editor(editor.filter(|_| row.editing).cloned());
    let day = row.day.then(|| Divider::day(row.message.timestamp));
    div()
        .flex()
        .flex_col()
        .w_full()
        .children(row.above.map(|above| edge(above, session, cx)))
        .children(day)
        .child(message)
        .into_any_element()
}
