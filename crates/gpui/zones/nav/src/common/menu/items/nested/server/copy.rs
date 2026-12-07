// The second menu of « Copier les infos du serveur »: the server's ID and its icon's link.
use gpui::{ClipboardItem, SharedString};
use selixyyap_core::{
    application::{Application, network_id},
    i18n::tr,
};
use selixyyap_gpui_kit::MenuItem;

fn copying(id: String, label: &'static str, text: String) -> MenuItem {
    MenuItem::new(SharedString::from(id), label)
        .on_click(move |_, _, cx| cx.write_to_clipboard(ClipboardItem::new_string(text.clone())))
}

pub(in crate::common::menu::items) fn server_info(
    id: &str,
    app: &Application,
    place: &str,
) -> Vec<MenuItem> {
    let icon = app
        .state
        .servers
        .iter()
        .find(|server| server.id == place)
        .and_then(|server| server.icon.clone());
    let mut rows = vec![copying(
        format!("{id}-id"),
        tr("place_menus.copy_server_id"),
        network_id(place).to_owned(),
    )];
    if let Some(link) = icon {
        rows.push(copying(
            format!("{id}-icon"),
            tr("place_menus.copy_server_icon_link"),
            link,
        ));
    }
    rows
}
