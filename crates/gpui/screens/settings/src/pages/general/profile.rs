use gpui::{AnyElement, Entity, IntoElement};
use selixyyap_gpui_profile::ProfileEditor;

use crate::common::Ui;

pub(crate) fn profile_page(_ui: Ui<'_>, profile: &Entity<ProfileEditor>) -> Vec<AnyElement> {
    vec![profile.clone().into_any_element()]
}
