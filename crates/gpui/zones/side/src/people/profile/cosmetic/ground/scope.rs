use selixyyap_core::chat::Profile;
use selixyyap_gpui_kit::{ThemeScope, metrics, scoped_theme, standard_light};
use selixyyap_profile::light_profile;

pub(super) fn light(profile: &Profile) -> bool {
    profile.theme.is_some_and(|[primary, _]| light_profile(primary))
}

pub fn profile_scope(profile: &Profile) -> Option<ThemeScope> {
    light(profile).then(|| scoped_theme(standard_light()))
}

pub fn edge(profile: &Profile) -> f32 {
    if profile.theme.is_some() {
        2. * metrics::PROFILE_THEME_EDGE
    } else {
        0.
    }
}
