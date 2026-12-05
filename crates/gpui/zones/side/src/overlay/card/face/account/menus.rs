use std::rc::Rc;

use gpui::{
    AnyElement, App, ClipboardItem, Context, Div, Entity, IntoElement, ParentElement, Styled,
    Window, canvas, div, px,
};
use selixyyap_chat::{ChatContext, people::presence_glyph};
use selixyyap_core::{
    application::{Action, ProfileView},
    i18n::tr,
};
use selixyyap_gpui_kit::{Glyph, Icon, MenuItem, MenuOverlay, color, metrics, theme};
use selixyyap_gpui_session::Session;

use super::{
    games::game_collection,
    status::{STATUSES, StatusMenu, Submenu},
};
use crate::overlay::card::{PersonCard, face::{Foot, Press}};

const ACCOUNT_AVATAR: f32 = 40.;

type Toggle = Rc<dyn Fn(Option<Submenu>, &mut Window, &mut App)>;

struct Account<'a> {
    session: &'a Entity<Session>,
    user: &'a str,
    status: &'a str,
    edit: Press,
    toggle: Toggle,
}

fn status_row(account: &Account<'_>, menu: &StatusMenu, cx: &App) -> MenuItem {
    let (_, text, presence, _) = STATUSES
        .iter()
        .find(|(status, ..)| *status == account.status)
        .copied()
        .unwrap_or(STATUSES[0]);
    let cell = menu.row.clone();
    let ground = color(theme(cx).raised);
    let glyph = div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .size(px(metrics::ICON_SMALL))
        .child(presence_glyph(presence, ACCOUNT_AVATAR, ground, theme(cx)))
        .child(
            canvas(move |bounds, _, _| cell.set(Some(bounds)), |_, _, _, _| {})
                .absolute()
                .size_full(),
        );
    let toggle = account.toggle.clone();
    MenuItem::new("account-status", tr(text))
        .leading(glyph)
        .submenu()
        .on_hover(move |over, window, cx| {
            if *over {
                toggle(Some(Submenu::Status), window, cx);
            }
        })
}

fn switch_row(account: &Account<'_>, menu: &StatusMenu) -> MenuItem {
    let cell = menu.switch_row.clone();
    let glyph = div()
        .relative()
        .child(Glyph::new(Icon::User).size(metrics::ICON_SMALL))
        .child(
            canvas(move |bounds, _, _| cell.set(Some(bounds)), |_, _, _, _| {})
                .absolute()
                .size_full(),
        );
    let toggle = account.toggle.clone();
    MenuItem::new("account-switch", tr("account.switch_accounts"))
        .leading(glyph)
        .submenu()
        .on_hover(move |over, window, cx| {
            if *over {
                toggle(Some(Submenu::Accounts), window, cx);
            }
        })
}

fn closing(toggle: &Toggle) -> impl Fn(&bool, &mut Window, &mut App) + 'static {
    let toggle = toggle.clone();
    move |over, window, cx| {
        if *over {
            toggle(None, window, cx);
        }
    }
}

fn account_menus(
    account: Account<'_>,
    menu: &StatusMenu,
    games: Option<AnyElement>,
    cx: &App,
) -> Div {
    let edit = account.edit.clone();
    let (user, session) = (account.user.to_owned(), account.session.clone());
    let profile = MenuOverlay::new("account-profile-menu")
        .item(
            MenuItem::new("account-edit", tr("common.edit_profile"))
                .icon(Icon::Pencil)
                .on_hover(closing(&account.toggle))
                .on_click(move |event, window, cx| edit(event, window, cx)),
        )
        .item(status_row(&account, menu, cx));
    let ids = MenuOverlay::new("account-id-menu")
        .item(switch_row(&account, menu))
        .item(
            MenuItem::new("account-copy-id", tr("common.copy_user_id"))
                .icon(Icon::IdFilled)
                .on_hover(closing(&account.toggle))
                .on_click(move |_, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(user.clone()));
                    session.update(cx, |session, cx| {
                        session.dispatch(Action::CloseProfile, cx);
                    });
                }),
        );
    div()
        .flex()
        .flex_col()
        .gap(px(metrics::SPACE_SM))
        .children(games)
        .child(profile.into_any_element())
        .child(ids.into_any_element())
}

pub fn account_foot(
    card: &PersonCard,
    view: &ProfileView,
    (edit, chat): (Press, &ChatContext),
    cx: &Context<'_, PersonCard>,
) -> Foot {
    let games = game_collection(&view.profile, chat, &card.session, cx);
    let status = card
        .session
        .read(cx)
        .state()
        .discord_presence
        .clone()
        .unwrap_or_default();
    let toggled = cx.listener(|card: &mut PersonCard, open: &Option<Submenu>, _, cx| {
        if card.status.open != *open {
            card.status.open = *open;
            cx.notify();
        }
    });
    let account = Account {
        session: &card.session,
        user: &view.profile.id,
        status: &status,
        edit,
        toggle: Rc::new(move |open, window, cx| toggled(&open, window, cx)),
    };
    Foot::Account(account_menus(account, &card.status, games, cx).into_any_element())
}
