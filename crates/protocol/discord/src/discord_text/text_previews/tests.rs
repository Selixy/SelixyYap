use std::sync::Arc;

use selixyyap_model::text_preview::TextPreview;

use super::TextCache;

fn preview(bytes: usize) -> Arc<TextPreview> {
    Arc::new(TextPreview {
        content: "a".repeat(bytes),
        left: 0,
    })
}

#[test]
fn the_cache_lets_the_oldest_text_go_past_its_bytes() {
    let mut cache = TextCache::default();
    for name in 0..30 {
        cache.insert(name.to_string(), preview(50_000));
    }
    assert!(cache.get("0").is_none());
    assert!(cache.get("29").is_some());
}
