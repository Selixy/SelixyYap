use crate::privacy::{Privacy, varint_of};
use crate::settings::{message, wrapped_varint};

const STREAM_NOTIFICATIONS: u64 = 7;
const FRIEND_ONLINE: u64 = 12;
const FRIEND_ANNIVERSARY: u64 = 14;
const PROFILE_UPDATES: u64 = 16;
const UPCOMING_EVENT: u64 = 22;

pub(crate) const REACTIONS_FIELD: u64 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    GoLive,
    FriendAnniversary,
    FriendOnline,
    UpcomingEvent,
    ProfileUpdates,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reactions {
    All = 0,
    DirectMessages = 1,
    Never = 2,
}

impl Notice {
    pub(crate) fn field(self) -> u64 {
        match self {
            Self::GoLive => STREAM_NOTIFICATIONS,
            Self::FriendAnniversary => FRIEND_ANNIVERSARY,
            Self::FriendOnline => FRIEND_ONLINE,
            Self::UpcomingEvent => UPCOMING_EVENT,
            Self::ProfileUpdates => PROFILE_UPDATES,
        }
    }
}

impl Privacy {
    pub fn notice(&self, notice: Notice) -> bool {
        let group = match notice {
            Notice::GoLive => self.voice(),
            _ => self.notifications(),
        };
        message(group, notice.field()).is_none_or(|value| wrapped_varint(value) != 0)
    }

    pub fn reaction_notices(&self) -> Reactions {
        match varint_of(self.notifications(), REACTIONS_FIELD) {
            Some(1) => Reactions::DirectMessages,
            Some(2) => Reactions::Never,
            _ => Reactions::All,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::privacy::{Change, write};

    #[test]
    fn what_i_receive_is_not_what_my_friends_receive_about_me() {
        let mut privacy = Privacy::default();
        assert!(privacy.notice(Notice::FriendOnline) && privacy.notice(Notice::GoLive));
        for notice in [Notice::FriendOnline, Notice::GoLive] {
            privacy.update(&write("", &Change::Notice(notice, false)));
            assert!(!privacy.notice(notice));
        }
        assert!(privacy.notify_online() && privacy.notify_go_live());
        privacy.apply(&Change::ReactionNotices(Reactions::DirectMessages));
        assert_eq!(privacy.reaction_notices(), Reactions::DirectMessages);
    }
}
