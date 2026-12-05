// Le sous-menu du statut, à droite de la carte du compte, et la place que la carte lui laisse.
use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, ClickEvent, Entity, IntoElement, ParentElement, Pixels, Styled,
    Window, canvas, div, point, px,
};
use selixyyap_chat::people::presence_glyph;
use selixyyap_core::{application::Action, chat::Presence, i18n::tr};
use selixyyap_gpui_kit::{Menu, MenuItem, Popout, color, metrics, theme};
use selixyyap_gpui_session::Session;

pub(super) type Status = (&'static str, &'static str, Presence, Option<&'static str>);

pub(super) const STATUSES: [Status; 4] = [
    ("online", "common.online", Presence::Online, None),
    ("idle", "status.idle", Presence::Idle, None),
    (
        "dnd",
        "status.do_not_disturb",
        Presence::DoNotDisturb,
        Some("status.dnd_description"),
    ),
    (
        "invisible",
        "status.invisible",
        Presence::Offline,
        Some("status.invisible_description"),
    ),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Submenu {
    Status,
    Accounts,
}

#[derive(Default)]
pub struct StatusMenu {
    pub open: Option<Submenu>,
    pub row: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub switch_row: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub menu: Rc<Cell<Option<Bounds<Pixels>>>>,
}

fn entry(
    session: &Entity<Session>,
    (status, text, presence, under): Status,
    cx: &App,
) -> MenuItem {
    let timed = durations(session, status);
    let session = session.clone();
    let ground = color(theme(cx).raised);
    let glyph = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(metrics::ICON_MEDIUM))
        .child(presence_glyph(presence, STATUS_AVATAR, ground, theme(cx)));
    let item = MenuItem::new(status, tr(text))
        .leading(glyph)
        .on_click(move |_, _, cx| {
            session.update(cx, |session, cx| {
                session.dispatch(Action::SetStatus(status.to_owned()), cx);
                session.dispatch(Action::CloseProfile, cx);
            });
        });
    let item = match under {
        Some(under) => item.sublabel(tr(under)),
        None => item,
    };
    match presence {
        Presence::Online => item,
        _ => item.children(timed),
    }
}

const MINUTE_MS: u64 = 60_000;

const DURATIONS: [(&str, u64); 5] = [
    ("status.for_15_minutes", 15 * MINUTE_MS),
    ("status.for_1_hour", 60 * MINUTE_MS),
    ("status.for_8_hours", 8 * 60 * MINUTE_MS),
    ("status.for_24_hours", 24 * 60 * MINUTE_MS),
    ("status.for_3_days", 3 * 24 * 60 * MINUTE_MS),
];

fn durations(session: &Entity<Session>, status: &'static str) -> Vec<MenuItem> {
    let chosen = |for_ms: Option<u64>| {
        let session = session.clone();
        move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
            let action = match for_ms {
                Some(for_ms) => Action::SetStatusFor(status.to_owned(), for_ms),
                None => Action::SetStatus(status.to_owned()),
            };
            session.update(cx, |session, cx| {
                session.dispatch(action, cx);
                session.dispatch(Action::CloseProfile, cx);
            });
        }
    };
    DURATIONS
        .iter()
        .map(|&(text, for_ms)| {
            MenuItem::new((status, for_ms as usize), tr(text)).on_click(chosen(Some(for_ms)))
        })
        .chain([MenuItem::new((status, 0usize), tr("status.forever")).on_click(chosen(None))])
        .collect()
}

const STATUS_AVATAR: f32 = 32.;

pub fn status_menu(
    session: &Entity<Session>,
    state: &StatusMenu,
    card_right: Pixels,
    cx: &App,
) -> Option<AnyElement> {
    let row = state.row.get().filter(|_| state.open == Some(Submenu::Status))?;
    let x = card_right - px(metrics::ACCOUNT_STATUS_MENU_OVERLAP);
    let top = row.top() - px(metrics::SPACE_XS);
    let mut entries = STATUSES.iter().map(|&each| entry(session, each, cx));
    let first = entries.next()?;
    let menu = entries.fold(Menu::new("account-status-menu").item(first).separator(), Menu::item);
    let cell = state.menu.clone();
    let traced = div()
        .child(menu.w(px(metrics::ACCOUNT_STATUS_MENU_WIDTH)))
        .child(
            canvas(move |bounds, _, _| cell.set(Some(bounds)), |_, _, _, _| {})
                .absolute()
                .size_full(),
        );
    Some(
        Popout::new("account-status", point(x, top))
            .bare()
            .child(traced)
            .into_any_element(),
    )
}
