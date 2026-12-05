use gpui::{App, ClickEvent, Context, Entity, ParentElement, Styled, Window, div, px};
use selixyyap_core::{
    application::{Action, INVITE_AGES, INVITE_USES, InviteDialog},
    i18n::{self, tr},
};
use selixyyap_dialogs::{INVITE_AGE_LABELS, INVITE_USE_LABELS, invite_expiry, invite_landing};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, metrics};
use selixyyap_gpui_session::Session;

use super::{Invite, friends::friends, link::link_box};
use crate::common::{Host, Sheet, choices, label, labeled, link, note, problem, sending, stack};

pub(super) fn place_of(list: &[u32], value: u32) -> usize {
    list.iter().position(|known| *known == value).unwrap_or(0)
}

fn editing(
    on: bool,
    cx: &Context<'_, Host<Invite>>,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    cx.listener(move |host, _, window, cx| {
        if let Some(shown) = host.shown() {
            shown.editing = on;
        }
        host.refocus(window);
        cx.notify();
    })
}

fn settings(shown: &Invite, invite: &InviteDialog, cx: &Context<'_, Host<Invite>>) -> Sheet {
    let ages = choices(
        "invite-age",
        INVITE_AGE_LABELS.map(tr),
        shown.age,
        |shown: &mut Invite, index| {
            shown.age = index;
            None
        },
        cx,
    );
    let uses = choices(
        "invite-uses",
        INVITE_USE_LABELS.map(tr),
        shown.uses,
        |shown: &mut Invite, index| {
            shown.uses = index;
            None
        },
        cx,
    );
    let (max_age, max_uses) = (INVITE_AGES[shown.age], INVITE_USES[shown.uses]);
    let again = sending(
        "invite-new",
        tr("server_dialogs.generate_a_new_link"),
        move || Action::MakeInvite { max_age, max_uses },
        cx,
    );
    let back = Button::new("invite-back", tr("server_dialogs.back"))
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Lg)
        .flex_1()
        .on_click(editing(false, cx));
    Sheet::new("invite")
        .title(tr("server_dialogs.edit_invite_link"))
        .child(link_box(shown, invite, cx))
        .children(invite.error.clone().map(|error| problem(error, cx)))
        .child(labeled(tr("server_dialogs.expire_after"), ages))
        .child(labeled(tr("server_dialogs.max_number_of_uses"), uses))
        .footer(back)
        .footer(again.disabled(invite.making))
}

pub(super) fn body(
    shown: &Invite,
    invite: &InviteDialog,
    session: &Entity<Session>,
    cx: &Context<'_, Host<Invite>>,
) -> Sheet {
    if shown.editing {
        return settings(shown, invite, cx);
    }
    let title = i18n::fill(tr("server_dialogs.invite_friends_to"), &[&invite.server]);
    let edit = link(
        "invite-edit",
        tr("server_dialogs.edit_invite_link"),
        editing(true, cx),
        cx,
    );
    let lasting = invite.link.is_some().then(|| {
        div()
            .flex()
            .items_center()
            .gap(px(metrics::SPACE_XXS))
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .child(note(invite_expiry(invite), cx))
            .child(edit)
    });
    let link = stack()
        .child(label(tr("server_dialogs.or_send_a_link")))
        .child(link_box(shown, invite, cx))
        .children(lasting);
    Sheet::new("invite")
        .title(title)
        .subtitle(invite_landing(invite))
        .child(shown.search.clone())
        .child(friends(shown, invite, session, cx))
        .child(link)
}
