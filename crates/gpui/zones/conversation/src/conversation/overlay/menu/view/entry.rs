use gpui::Context;
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Icon, Menu, MenuItem};

use crate::conversation::overlay::menu::{Choice, MessageMenu};

fn look(choice: Choice) -> (&'static str, &'static str, Icon) {
    match choice {
        Choice::Resend => ("resend", "menus.resend_message", Icon::RefreshCw),
        Choice::Discard => ("discard", "menus.delete_message", Icon::Trash2),
        Choice::AddReaction => ("add-reaction", "common.add_reaction", Icon::Smile),
        Choice::ViewReactions => ("view-reactions", "menus.view_reactions", Icon::Users),
        Choice::CopyText => ("copy-text", "menus.copy_text", Icon::Copy),
        Choice::Edit => ("edit", "menus.edit_message", Icon::Pencil),
        Choice::Reply => ("reply", "common.reply", Icon::Reply),
        Choice::Forward => ("forward", "menus.forward", Icon::Forward),
        Choice::Thread => ("thread", "menus.create_thread", Icon::Thread),
        Choice::MarkUnread => ("unread", "menus.mark_unread", Icon::ChatUnread),
        Choice::CopyId => ("copy-id", "menus.copy_message_id", Icon::IdFilled),
        Choice::Report => ("report", "menus.report_message", Icon::Flag),
        Choice::Pin { pinned: false } => ("pin", "menus.pin_message", Icon::Pin),
        Choice::Pin { pinned: true } => ("unpin", "menus.unpin_message", Icon::PinOff),
        Choice::CopyLink => ("copy-link", "menus.copy_message_link", Icon::Link),
        Choice::Delete => ("delete", "menus.delete_message", Icon::Trash2),
    }
}

fn entry(choice: Choice, cx: &Context<'_, MessageMenu>) -> MenuItem {
    let (id, key, icon) = look(choice);
    let click = cx.listener(move |menu, event: &gpui::ClickEvent, window, cx| {
        menu.choose(choice, event.modifiers().shift, window, cx);
    });
    let item = MenuItem::new(id, tr(key)).icon(icon).on_click(click);
    match choice {
        Choice::Delete | Choice::Discard | Choice::Report => item.danger(),
        Choice::AddReaction => item.submenu(),
        _ => item,
    }
}

fn group(choice: Choice) -> u8 {
    match choice {
        Choice::Resend | Choice::AddReaction | Choice::ViewReactions => 0,
        Choice::Edit | Choice::Reply | Choice::Forward | Choice::Thread => 1,
        Choice::CopyText | Choice::Pin { .. } | Choice::MarkUnread | Choice::CopyLink => 2,
        Choice::Report | Choice::Delete | Choice::Discard => 3,
        Choice::CopyId => 4,
    }
}

pub(super) fn entries(start: Menu, rows: &[Choice], cx: &mut Context<'_, MessageMenu>) -> Menu {
    let mut last = None;
    let menu = rows.iter().fold(start, |menu, choice| {
        let starts = group(*choice);
        let menu = match last.replace(starts) {
            Some(before) if before != starts => menu.separator(),
            _ => menu,
        };
        menu.item(entry(*choice, cx))
    });
    menu
}
