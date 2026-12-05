use selixyyap_core::application::{Action, Ownership, OwnershipInput};

use crate::common::Want;

pub(super) const SERVER_NAME: &str = "delete-server-name";
pub(super) const CODE: &str = "transfer-code";

fn input(key: &'static str, value: &str) -> Want {
    Want::new(key, value, |screen, _, text, cx| {
        screen.dispatch(Action::Ownership(OwnershipInput::Type(text)), cx);
    })
    .submit(|screen, _, cx| {
        screen.dispatch(Action::Ownership(OwnershipInput::Confirm), cx);
    })
    .focused()
}

pub(crate) fn ownership_fields(ownership: Option<&Ownership>) -> Vec<Want> {
    match ownership {
        Some(Ownership::Delete(ask)) if ask.by_name => vec![input(SERVER_NAME, &ask.typed)],
        Some(Ownership::Transfer(ask)) => ask
            .code
            .as_deref()
            .map(|code| input(CODE, code))
            .into_iter()
            .collect(),
        _ => Vec::new(),
    }
}
