mod devices;
mod profile;
mod test;
mod tuning;

use gpui::{AnyElement, IntoElement};

use crate::common::{Ui, rule};

pub(super) fn input_rows(ui: Ui<'_>) -> Vec<AnyElement> {
    let mut rows = devices::devices_section(ui);
    rows.push(test::test_row(ui));
    rows.push(rule().into_any_element());
    rows.extend(profile::profile_rows(ui));
    rows.push(tuning::tuning_row(ui));
    rows
}
