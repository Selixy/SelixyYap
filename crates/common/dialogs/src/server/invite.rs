use selixyyap_core::{
    application::InviteDialog,
    i18n::{self, later, tr},
};

pub const INVITE_AGE_LABELS: [&str; 7] = [
    later("common.30_min"),
    later("server_dialogs.1_hr"),
    later("server_dialogs.6_hr"),
    later("server_dialogs.12_hr"),
    later("common.1_day"),
    later("server_dialogs.7_days"),
    later("common.never"),
];
pub const INVITE_USE_LABELS: [&str; 7] = [
    later("server_dialogs.no_limit"),
    "1",
    "5",
    "10",
    "25",
    "50",
    "100",
];

const HALF_HOUR: u32 = 1800;
const HOUR: u32 = 3600;
const DAY: u32 = 86_400;

pub fn invite_landing(invite: &InviteDialog) -> String {
    let place = if invite.voice {
        invite.channel.clone()
    } else {
        format!("#{}", invite.channel)
    };
    i18n::fill(tr("server_dialogs.they_ll_land_in"), &[&place])
}

pub fn invite_expiry(invite: &InviteDialog) -> String {
    match invite.max_age {
        0 => tr("server_dialogs.link_never_expires").to_owned(),
        HALF_HOUR => tr("server_dialogs.link_expires_in_30_minutes").to_owned(),
        HOUR => tr("server_dialogs.link_expires_in_an_hour").to_owned(),
        DAY => tr("server_dialogs.link_expires_in_a_day").to_owned(),
        age if age % DAY == 0 => {
            i18n::fill(tr("server_dialogs.link_expires_in_days"), &[&(age / DAY)])
        }
        age => i18n::fill(tr("server_dialogs.link_expires_in_hours"), &[&(age / HOUR)]),
    }
}
