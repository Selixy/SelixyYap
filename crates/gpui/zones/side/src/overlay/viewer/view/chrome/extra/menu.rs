use gpui::{
    AnyElement, App, ClipboardItem, Context, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Styled, WeakEntity, Window, div, px,
};
use selixyyap_core::{
    chat::{Attachment, ChatMessage},
    i18n::tr,
};
use selixyyap_gpui_kit::{Icon, Menu, MenuItem, metrics, themed, viewer_theme};
use selixyyap_side::details_size;

use crate::overlay::viewer::state::{Shown, Viewer};

fn entry(id: &'static str, label: &'static str, icon: Icon, value: String) -> MenuItem {
    MenuItem::new(id, tr(label))
        .icon(icon)
        .on_click(move |_, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(value.clone()));
        })
}

fn copying(id: &'static str, label: &'static str, value: String) -> MenuItem {
    MenuItem::new(id, tr(label))
        .sublabel(value.clone())
        .on_click(move |_, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(value.clone()));
        })
}

fn details(attachment: &Attachment) -> Vec<MenuItem> {
    let name = copying(
        "viewer-filename",
        "image_viewer.filename",
        attachment.name.clone(),
    );
    let size = attachment
        .dimensions
        .zip(attachment.size)
        .map(|((width, height), size)| {
            let value = details_size((width, height), size);
            copying("viewer-size", "image_viewer.size", value)
        });
    std::iter::once(name).chain(size).collect()
}

fn dismissing(viewer: WeakEntity<Viewer>) -> impl Fn(&mut Window, &mut App) {
    move |_, cx| {
        let closed = viewer.update(cx, |viewer, cx| {
            viewer.menu = false;
            cx.notify();
        });
        if let Err(error) = closed {
            tracing::debug!(%error, "the viewer closed before its menu");
        }
    }
}

impl Viewer {
    pub(in crate::overlay::viewer::view::chrome) fn more_menu(
        &self,
        shown: &Shown,
        message: &ChatMessage,
        cx: &Context<'_, Self>,
    ) -> Option<AnyElement> {
        if !self.menu {
            return None;
        }
        let attachment = &message.attachments[shown.index];
        let developer = self.session.read(cx).state().discord_developer_mode == Some(true);
        let link = attachment.url.as_ref().map(|url| {
            let label = "image_viewer.copy_media_link";
            entry("viewer-copy-link", label, Icon::Link, url.to_string())
        });
        let id = attachment.id.as_ref().filter(|_| developer).map(|id| {
            let label = "image_viewer.copy_attachment_id";
            entry("viewer-copy-id", label, Icon::IdFilled, id.to_string())
        });
        let view = MenuItem::new("viewer-details", tr("image_viewer.view_details"))
            .children(details(attachment));
        let items = link.into_iter().chain([view]).chain(id);
        let menu = items
            .fold(Menu::new("viewer-menu"), Menu::item)
            .on_dismiss(dismissing(cx.entity().downgrade()));
        let place = div()
            .absolute()
            .top(px(metrics::VIEWER_MENU_TOP))
            .right(px(metrics::VIEWER_MENU_END))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(themed(viewer_theme(cx), menu));
        Some(place.into_any_element())
    }
}
