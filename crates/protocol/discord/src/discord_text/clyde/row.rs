use std::sync::Arc;

use selixyyap_model::chat::{CLYDE_AVATAR, ChatMessage};

use super::Clyde;
use crate::discord_text::{Discord, render::rendered};

const EPHEMERAL: u64 = 1 << 6;

fn row(
    clyde: &Clyde,
    body: String,
    mentions: Vec<selixyyap_model::mention::Mentioned>,
) -> ChatMessage {
    let id = format!("c:{}", clyde.after);
    ChatMessage {
        id: id.clone(),
        item: id,
        flags: EPHEMERAL,
        author: "Clyde".to_owned(),
        avatar: Some(CLYDE_AVATAR.to_owned()),
        bot: true,
        verified_app: true,
        body,
        mentions,
        formatted: true,
        time: selixyyap_i18n::clock::time(clyde.at),
        timestamp: clyde.at,
        ..ChatMessage::default()
    }
}

pub(in crate::discord_text) fn push_rows<'a>(
    rows: &mut Vec<Arc<ChatMessage>>,
    clydes: impl Iterator<Item = &'a Clyde>,
    discord: &Discord,
) {
    for clyde in clydes {
        let (body, mentions) = rendered(discord, None, &clyde.text);
        rows.push(Arc::new(row(clyde, body, mentions)));
    }
}
