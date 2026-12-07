// Les colonnes, tailles de page et durées des pages Membres et Invitations.

use selixyyap_core::i18n::later;
use std::time::Duration;

pub const SETTLE: Duration = Duration::from_millis(300);

pub const MEMBER_COLUMNS: [(&str, u16); 6] = [
    (later("common.name"), 117),
    (later("server_settings.people.member_since"), 86),
    (later("server_settings.people.joined_discord"), 83),
    (later("server_settings.people.join_method"), 104),
    (later("common.roles"), 141),
    (later("server_settings.people.signals"), 116),
];

pub const JOIN_COLUMN: usize = 3;

pub const INVITE_COLUMNS: [(&str, u16); 5] = [
    (later("server_settings.people.inviter"), 4),
    (later("server_settings.people.invite_code"), 3),
    (later("server_settings.people.uses"), 1),
    (later("server_settings.people.expires"), 2),
    (later("common.roles"), 2),
];

pub const PAGE_SIZES: [&str; 4] = ["12", "25", "50", "100"];

pub const PAUSES: [&str; 6] = [
    later("common.1_hour"),
    later("server_settings.people.2_hours"),
    later("common.4_hours"),
    later("server_settings.people.6_hours"),
    later("server_settings.people.12_hours"),
    later("server_settings.people.24_hours"),
];

pub const DISCORD_EPOCH: u64 = 1_420_070_400_000;
