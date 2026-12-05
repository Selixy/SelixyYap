// Les signaux d'un membre (messages, mise en sourdine, spam, quarantaine) et la couleur de son nom.

use selixyyap_core::{
    chat::{ListedMember, ServerRole},
    i18n::{self, tr},
};

use super::time_left;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signal {
    Dms,
    TimedOut,
    Spam,
    Quarantined,
}

pub fn signals(listed: &ListedMember, now: u64) -> Vec<(Signal, String)> {
    let mut found = Vec::new();
    if listed.unusual_dms {
        found.push((
            Signal::Dms,
            tr("server_settings.people.sent_excessive_dms_to_non_friend_server").to_owned(),
        ));
    }
    if listed.timed_out_until > now {
        let left = (listed.timed_out_until - now).div_ceil(1000);
        found.push((
            Signal::TimedOut,
            i18n::fill(tr("server_settings.people.timed_out_for"), &[&time_left(left)]),
        ));
    }
    if listed.spammer {
        found.push((
            Signal::Spam,
            tr("server_settings.people.engaged_in_suspected_spam_activity").to_owned(),
        ));
    }
    if listed.quarantined {
        found.push((
            Signal::Quarantined,
            tr("server_settings.people.user_can_t_talk_in_server_until_they_cha").to_owned(),
        ));
    }
    found
}

pub fn name_colour(listed: &ListedMember, roles: &[ServerRole]) -> Option<u32> {
    roles
        .iter()
        .filter(|role| listed.roles.contains(&role.id))
        .find_map(|role| role.color.filter(|colour| *colour != 0))
}
