use gpui::{
    AnyElement, App, ClickEvent, Entity, FontWeight, IntoElement, ParentElement, Pixels, Styled,
    Window,
    div, px,
};
use selixyyap_core::{
    application::{Action, InboxTab},
    i18n::tr,
};
use selixyyap_gpui_kit::{
    Glyph, Icon, IconButton, Scroller, Scrollbar, Tab, border_subtle, color, metrics, theme,
};
use selixyyap_gpui_session::Session;

use super::cards::{mentions, unreads};

pub(super) fn act(
    session: &Entity<Session>,
    action: impl Fn() -> Action + 'static,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let session = session.clone();
    move |_, _, cx| {
        session.update(cx, |session, cx| session.dispatch(action(), cx));
    }
}

fn title(session: &Entity<Session>, tab: InboxTab, cx: &App) -> AnyElement {
    let ink = color(theme(cx).text);
    let mark_all = (tab == InboxTab::Unreads).then(|| {
        IconButton::new("inbox-mark-all", Icon::TickDouble)
            .secondary()
            .tooltip(tr("window_bar.mark_all_as_read"))
            .on_click(act(session, || Action::MarkInboxRead))
    });
    div()
        .flex()
        .items_center()
        .h(px(metrics::BUTTON_SM + 2.0 * metrics::BORDER))
        .child(
            div().mr(px(metrics::SPACE_XS)).child(
                Glyph::new(Icon::Inbox)
                    .size(metrics::ICON_MEDIUM)
                    .color(ink),
            ),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(ink)
                .text_size(px(metrics::TITLE_TEXT_SIZE))
                .line_height(px(metrics::TITLE_LINE_HEIGHT))
                .font_weight(FontWeight::SEMIBOLD)
                .child(tr("window_bar.inbox")),
        )
        .children(mark_all)
        .into_any_element()
}

fn tabs(session: &Entity<Session>, chosen: InboxTab, cx: &App) -> AnyElement {
    let tab = |id: &'static str, words: &'static str, which: InboxTab| {
        Tab::new(id, tr(words))
            .underline()
            .selected(which == chosen)
            .on_click(act(session, move || Action::InboxTab(which)))
    };
    div()
        .flex()
        .gap(px(metrics::UNDERLINE_TAB_GAP))
        .mt(px(metrics::SPACE_MD))
        .mx(px(-metrics::SPACE_MD))
        .border_b(px(metrics::BORDER))
        .border_color(color(border_subtle(cx)))
        .child(tab("inbox-unreads", "window_bar.unreads", InboxTab::Unreads))
        .child(tab("inbox-mentions", "window_bar.mentions", InboxTab::Mentions))
        .into_any_element()
}

pub(super) fn panel(session: &Entity<Session>, height: Pixels, cx: &App) -> Option<AnyElement> {
    let state = session.read(cx).state();
    let inbox = state.inbox.as_ref()?;
    let cards = match inbox.tab {
        InboxTab::Unreads => unreads(session, state, cx),
        InboxTab::Mentions => mentions(session, state, inbox, cx),
    };
    let header = div()
        .flex()
        .flex_col()
        .px(px(metrics::SPACE_MD))
        .pt(px(metrics::SPACE_MD))
        .child(title(session, inbox.tab, cx))
        .child(tabs(session, inbox.tab, cx));
    let body = Scroller::new("inbox-cards")
        .bar(Scrollbar::ThinFade)
        .flex()
        .flex_col()
        .gap(px(metrics::INBOX_CARD_GAP))
        .p(px(metrics::SPACE_MD))
        .children(cards);
    Some(
        div()
            .flex()
            .flex_col()
            .w(px(metrics::INBOX_WIDTH))
            .h(height)
            .child(header)
            .child(body)
            .into_any_element(),
    )
}
