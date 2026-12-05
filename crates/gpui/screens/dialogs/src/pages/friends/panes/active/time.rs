// Le temps écoulé depuis le début d'une activité, dans la plus grande unité.

use std::time::{SystemTime, UNIX_EPOCH};

use selixyyap_core::i18n::{self, tr};

pub(super) fn elapsed(start: u64) -> Option<String> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?;
    let minutes = u64::try_from(now.as_millis()).ok()?.checked_sub(start)? / 60_000;
    Some(match (minutes / 60, minutes) {
        (0, 0) => tr("status.less_than_a_minute").to_owned(),
        (0, minutes) => i18n::fill(tr("status.min"), &[&minutes]),
        (hours, _) => i18n::fill(tr("status.hr"), &[&hours]),
    })
}
