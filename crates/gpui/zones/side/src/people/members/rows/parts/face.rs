use gpui::{Div, ParentElement, SharedString, Styled, div};
use selixyyap_chat::people::{Avatar, PlateLook, Status, plate, plate_color};
use selixyyap_core::chat::{ChatMember, Presence};
use selixyyap_gpui_kit::{color, metrics};

use crate::people::members::rows::RowLook;

const FACE: f32 = 32.;
const OFFLINE_DIM: f32 = 0.5;
const PLATE_WIDTH: f32 = metrics::MEMBERS_WIDTH - 2. * metrics::SPACE_XS - metrics::BORDER;

pub fn member_group(member: &ChatMember) -> SharedString {
    SharedString::from(format!("member-row-{}", member.id))
}

fn behind(look: &RowLook, member: &ChatMember, height: f32) -> Option<Div> {
    let worn = member.nameplate.as_ref().filter(|_| look.plates)?;
    let picture = look.chat.pictures.get(&worn.picture)?;
    let offline = member.presence == Some(Presence::Offline);
    Some(plate(PlateLook {
        picture,
        palette: plate_color(worn, look.colors.dark),
        group: member_group(member),
        selected: false,
        account: false,
        dim: if offline { OFFLINE_DIM } else { 1. },
        radius: metrics::RADIUS_SM,
        size: (PLATE_WIDTH, height),
        at: (-metrics::SPACE_XS, (FACE - height) / 2.),
    }))
}

pub fn face(look: &RowLook, member: &ChatMember, height: f32) -> Div {
    let status = member
        .presence
        .filter(|presence| *presence != Presence::Offline)
        .map(Status::from);
    let id = SharedString::from(format!("member-face-{}", member.id));
    let avatar = Avatar::new(id, member.name.clone(), look.chat.clone())
        .size(FACE)
        .picture(member.avatar.as_deref())
        .decoration(look.cosmetics.decoration(member.decoration.as_deref()))
        .status(status)
        .ground(color(look.colors.chat));
    div()
        .relative()
        .flex_none()
        .children(behind(look, member, height))
        .child(avatar)
}
