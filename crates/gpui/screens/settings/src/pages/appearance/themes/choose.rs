use std::path::Path;

use gpui::{App, ClickEvent, Entity, Window};
use selixyyap_core::{
    application::Action,
    selixyyap_discord::client_theme::{ClientTheme, Standard},
    standard_theme,
};
use selixyyap_gpui_kit::set_theme;
use selixyyap_gpui_session::Session;
use selixyyap_layout::{Layout, Themes, store};

pub fn choose_theme(layout: &mut Layout, root: &Path, cx: &mut App, id: &str) {
    let mut themes = Themes::read(layout);
    let Some((id, palette)) = themes
        .lookup(id)
        .map(|(id, palette)| (id.to_owned(), palette))
    else {
        return;
    };
    themes.choose(root, &id);
    layout.theme = Some(id);
    set_theme(cx, palette);
}

pub(super) fn own_theme(layout: &mut Layout, root: &Path, on: bool) {
    if layout.prefs.own_theme.unwrap_or(false) != on {
        layout.prefs.own_theme = Some(on);
        store(root, "own_theme", on);
    }
}

pub(super) fn keep_client(
    session: &Entity<Session>,
    standard: Standard,
    client: Option<ClientTheme>,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let session = session.clone();
    move |_, _, cx| {
        session.update(cx, |session, cx| {
            let root = session.root().to_path_buf();
            own_theme(session.layout_mut(), &root, false);
            choose_theme(
                session.layout_mut(),
                &root,
                cx,
                standard_theme::id(standard),
            );
            session.dispatch(
                Action::SetClientTheme {
                    standard,
                    client: client.clone(),
                },
                cx,
            );
            cx.notify();
        });
    }
}

pub(super) fn show_client(
    session: &Entity<Session>,
    client: ClientTheme,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let session = session.clone();
    move |_, _, cx| {
        session.update(cx, |session, cx| {
            session.dispatch(Action::ShowClientTheme(Some(Some(client.clone()))), cx);
        });
    }
}
