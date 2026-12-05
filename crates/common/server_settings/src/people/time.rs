use selixyyap_core::i18n::{self, tr};

pub fn ago(seconds: u64, account: bool) -> String {
    const DAY: u64 = 86_400;
    match seconds {
        0..DAY if account => tr("server_settings.people.1_day_ago").to_owned(),
        0..60 => tr("server_settings.people.just_now").to_owned(),
        60..3_600 => i18n::trn("{n} min ago", "{n} mins ago", (seconds / 60) as usize),
        3_600..DAY => i18n::trn("{n} hr ago", "{n} hrs ago", (seconds / 3_600) as usize),
        DAY..2_592_000 => i18n::trn("{n} day ago", "{n} days ago", (seconds / DAY) as usize),
        2_592_000..31_104_000 => i18n::trn(
            "{n} month ago",
            "{n} months ago",
            (seconds / 2_592_000) as usize,
        ),
        _ => i18n::trn(
            "{n} year ago",
            "{n} years ago",
            (seconds / 31_104_000) as usize,
        ),
    }
}

pub fn time_left(seconds: u64) -> String {
    let parts = [
        (seconds / 86_400, "d"),
        (seconds / 3_600 % 24, "h"),
        (seconds / 60 % 60, "m"),
        (seconds % 60, "s"),
    ];
    let first = parts.iter().position(|(count, _)| *count > 0).unwrap_or(3);
    parts[first..]
        .iter()
        .map(|(count, unit)| format!("{count}{unit}"))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn countdown(expires: Option<u64>, now: u64) -> String {
    let Some(expires) = expires else {
        return "∞".to_owned();
    };
    let left = expires.saturating_sub(now);
    let (days, hours, minutes, seconds) =
        (left / 86_400, left / 3_600 % 24, left / 60 % 60, left % 60);
    if days > 0 {
        format!("{days:02}:{hours:02}:{minutes:02}:{seconds:02}")
    } else {
        format!("{hours:02}:{minutes:02}:{seconds:02}")
    }
}
