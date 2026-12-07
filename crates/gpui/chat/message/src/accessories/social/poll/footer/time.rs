use selixyyap_core::i18n::tr;

const DAY: u64 = 86_400;
const HOUR: u64 = 3_600;
const MINUTE: u64 = 60;

fn unit(left: u64) -> (u64, &'static str) {
    if left / DAY > 1 {
        (left / DAY, "polls.d_left")
    } else if left / HOUR > 1 {
        (left / HOUR, "polls.h_left")
    } else if left >= MINUTE {
        (left / MINUTE, "polls.m_left")
    } else {
        (0, "polls.1m_left")
    }
}

pub(super) fn time_left(expiry: Option<u64>, now: u64) -> String {
    let (count, key) = unit(expiry.unwrap_or(now).saturating_sub(now));
    tr(key).replace("{}", &count.to_string())
}

#[cfg(test)]
mod tests {
    use super::{HOUR, MINUTE, unit};

    #[test]
    fn counts_in_the_largest_unit_past_one_as_discord() {
        assert_eq!(unit(34 * HOUR + 5), (34, "polls.h_left"));
        assert_eq!(unit(49 * HOUR), (2, "polls.d_left"));
        assert_eq!(unit(HOUR + 30 * MINUTE), (90, "polls.m_left"));
        assert_eq!(unit(MINUTE - 1), (0, "polls.1m_left"));
    }
}
