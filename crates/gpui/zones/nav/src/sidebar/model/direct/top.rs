use selixyyap_core::links::{NITRO, QUESTS, SHOP};
use selixyyap_gpui_kit::Icon;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TopKind {
    Friends,
    Nitro,
    Shop,
    Quests,
    Events,
    Browse,
    Members,
    Boosts,
}

impl TopKind {
    pub(crate) fn element(self) -> &'static str {
        match self {
            Self::Friends => "nav-friends",
            Self::Nitro => "nav-nitro",
            Self::Shop => "nav-shop",
            Self::Quests => "nav-quests",
            Self::Events => "nav-events",
            Self::Browse => "nav-browse",
            Self::Members => "nav-members",
            Self::Boosts => "nav-boosts",
        }
    }

    pub(crate) fn icon(self) -> Icon {
        match self {
            Self::Friends => Icon::Friends,
            Self::Nitro => Icon::Nitro,
            Self::Shop => Icon::Store,
            Self::Quests => Icon::Quests,
            Self::Events => Icon::CalendarFilled,
            Self::Browse => Icon::ChannelsAndRoles,
            Self::Members => Icon::ServerMembers,
            Self::Boosts => Icon::Gem,
        }
    }

    pub(crate) fn page(self) -> Option<&'static str> {
        match self {
            Self::Friends | Self::Events | Self::Browse | Self::Members | Self::Boosts => None,
            Self::Nitro => Some(NITRO),
            Self::Shop => Some(SHOP),
            Self::Quests => Some(QUESTS),
        }
    }
}
