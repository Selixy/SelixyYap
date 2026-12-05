use gpui::Context;
use selixyyap_core::application::{Action, RoleInput};

use crate::root::ServerSettings;

pub(super) fn search(
    screen: &mut ServerSettings,
    _: &str,
    text: String,
    cx: &mut Context<'_, ServerSettings>,
) {
    screen.dispatch(Action::Roles(RoleInput::Search(text)), cx);
}

pub(super) fn name(
    screen: &mut ServerSettings,
    _: &str,
    text: String,
    cx: &mut Context<'_, ServerSettings>,
) {
    screen.dispatch(Action::Roles(RoleInput::Name(text)), cx);
}

pub(super) fn permission_search(
    screen: &mut ServerSettings,
    _: &str,
    text: String,
    cx: &mut Context<'_, ServerSettings>,
) {
    screen.dispatch(Action::Roles(RoleInput::PermissionSearch(text)), cx);
}

pub(super) fn member_search(
    screen: &mut ServerSettings,
    _: &str,
    text: String,
    cx: &mut Context<'_, ServerSettings>,
) {
    screen.dispatch(Action::Roles(RoleInput::MemberSearch(text)), cx);
}

pub(super) fn candidates(
    screen: &mut ServerSettings,
    _: &str,
    text: String,
    cx: &mut Context<'_, ServerSettings>,
) {
    screen.dispatch(Action::Roles(RoleInput::FindCandidates(text)), cx);
}
