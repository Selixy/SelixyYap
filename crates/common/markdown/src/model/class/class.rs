use selixyyap_core::discord::{DiscordRoute, discord_route};

use crate::Run;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Plain,
    Link,
    Coloured,
    Mention,
    Code,
    Spoiler,
}

impl Class {
    pub fn of(run: &Run) -> Class {
        if run.hidden {
            return Class::Spoiler;
        }
        if run.code {
            return Class::Code;
        }
        match (run.color, run.link.as_deref()) {
            (Some(_), Some(link)) if is_mention(link) => Class::Mention,
            (Some(_), _) => Class::Coloured,
            (None, Some(_)) => Class::Link,
            (None, None) => Class::Plain,
        }
    }
}

fn is_mention(link: &str) -> bool {
    link.starts_with("selixyyap:user/")
        || link.starts_with("selixyyap:role/")
        || link.starts_with("selixyyap:channel/")
        || link == "selixyyap:everyone"
        || is_place(link)
}

fn is_place(link: &str) -> bool {
    matches!(
        discord_route(link),
        Some(DiscordRoute::Channel { .. } | DiscordRoute::Message { .. })
    )
}
