use selixyyap_core::i18n::{self, tr};

const MINUTE: u64 = 60;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;
const MONTH: u64 = 30 * DAY;

fn step(seconds: u64) -> (&'static str, u64) {
    match seconds {
        0..MINUTE => ("profile.recent.s_ago", seconds.max(1)),
        MINUTE..HOUR => ("profile.recent.m_ago", seconds / MINUTE),
        HOUR..DAY => ("profile.recent.h_ago", seconds / HOUR),
        DAY..MONTH => ("profile.recent.d_ago", seconds / DAY),
        _ => ("profile.recent.mo_ago", seconds / MONTH),
    }
}

pub(super) fn since(at_ms: u64, now_ms: u64) -> String {
    let (key, count) = step(now_ms.saturating_sub(at_ms) / 1_000);
    i18n::fill(tr(key), &[&count.to_string()])
}

#[cfg(test)]
mod tests {
    use super::step;

    #[test]
    fn the_age_takes_the_largest_unit_it_fills() {
        assert_eq!(step(0), ("profile.recent.s_ago", 1));
        assert_eq!(step(7_300), ("profile.recent.h_ago", 2));
        assert_eq!(step(4 * 86_400), ("profile.recent.d_ago", 4));
        assert_eq!(step(61 * 86_400), ("profile.recent.mo_ago", 2));
    }
}
