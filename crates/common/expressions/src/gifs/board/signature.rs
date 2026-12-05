use std::hash::{Hash, Hasher};

use selixyyap_core::application::AppState;

pub fn gif_signature(state: &AppState) -> u64 {
    let gifs = &state.gifs;
    let mut hasher = std::hash::DefaultHasher::new();
    (gifs.view as u8, &gifs.query, gifs.loading, &gifs.error).hash(&mut hasher);
    (gifs.home_loading, &gifs.home_error, gifs.categories.len()).hash(&mut hasher);
    gifs.results.len().hash(&mut hasher);
    gifs.results.first().map(|gif| &gif.url).hash(&mut hasher);
    gifs.trending_preview
        .as_ref()
        .map(|gif| &gif.src)
        .hash(&mut hasher);
    gifs.suggestions.hash(&mut hasher);
    state.favorite_gifs_changed.hash(&mut hasher);
    state.favorite_gifs.as_ref().map(Vec::len).hash(&mut hasher);
    hasher.finish()
}
