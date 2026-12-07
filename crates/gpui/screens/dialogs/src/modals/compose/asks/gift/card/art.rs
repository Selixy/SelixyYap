use gpui::{AnyElement, App, IntoElement, Styled, img, px};
use selixyyap_gpui_kit::{fetched_file, metrics};

pub(super) fn art(cx: &App) -> Vec<AnyElement> {
    [
        (
            "gift-cloud-big",
            metrics::GIFT_CLOUD_BIG,
            metrics::GIFT_CLOUD_BIG_OPACITY,
        ),
        (
            "gift-cloud-small",
            metrics::GIFT_CLOUD_SMALL,
            metrics::GIFT_CLOUD_SMALL_OPACITY,
        ),
        ("gift-wumpus", metrics::GIFT_WUMPUS, 1.0),
    ]
    .into_iter()
    .filter_map(|(name, [right, top, width, height], opacity)| {
        let file = fetched_file(cx, "illustrations", name)?;
        Some(
            img(file)
                .absolute()
                .right(px(right))
                .top(px(top))
                .w(px(width))
                .h(px(height))
                .opacity(opacity)
                .into_any_element(),
        )
    })
    .collect()
}
