use selixyyap_discord::{service::Status, token};

use crate::discord_text::Wake;

pub(crate) fn refused(wake: &Wake) -> bool {
    matches!(
        wake,
        Wake::Snapshot(Some(snapshot)) if snapshot.status == Status::SignedOut
    )
}

pub(crate) fn sign_out() {
    if let Err(error) = token::with_roster(|roster, vault| roster.sign_out(vault)) {
        tracing::warn!(%error, "could not sign the refused Discord account out");
    }
}
