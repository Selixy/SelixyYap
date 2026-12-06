use selixyyap_i18n::i18n::{fill, tr};

pub(crate) fn said(key: &'static str, values: &[&dyn std::fmt::Display]) -> String {
    fill(tr(key), values)
}
