mod devices;
mod levels;
mod profile;
mod test;

use gpui::{AnyElement, IntoElement};

use crate::common::{Ui, rule};

pub(super) fn input_rows(ui: Ui<'_>) -> Vec<AnyElement> {
    let mut rows = devices::devices_section(ui);
    rows.push(test::test_row(ui));
    rows.push(rule().into_any_element());
    let mut profile = profile::profile_rows(ui);
    profile.insert(1, levels::sensitivity_row(ui));
    rows.extend(profile);
    rows.push(levels::tuning_row(ui));
    rows
}
