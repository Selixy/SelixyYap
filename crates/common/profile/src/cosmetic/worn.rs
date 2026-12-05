use std::sync::Arc;

use selixyyap_core::{
    application::AppState,
    chat::{Profile, ProfileEffect},
};

pub fn worn_effect_shared<'a>(
    state: &'a AppState,
    profile: &Profile,
) -> Option<&'a Arc<ProfileEffect>> {
    let sku = state.cosmetics.effect(profile.effect.as_deref())?;
    state
        .profile_effects
        .iter()
        .find(|effect| effect.sku == sku)
}

pub fn worn_effect<'a>(state: &'a AppState, profile: &Profile) -> Option<&'a ProfileEffect> {
    worn_effect_shared(state, profile).map(|effect| &**effect)
}

pub fn effect_pictures(state: &AppState, profile: &Profile, plays: bool) -> Vec<String> {
    let Some(effect) = worn_effect(state, profile) else {
        return Vec::new();
    };
    let mut urls: Vec<String> = effect.still.iter().cloned().collect();
    if plays {
        urls.extend(effect.layers.iter().map(|layer| layer.src.clone()));
    }
    urls
}
