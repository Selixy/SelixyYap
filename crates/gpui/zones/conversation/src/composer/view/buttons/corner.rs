use gpui::{IntoElement, Styled, canvas};

use crate::composer::Composer;

pub(super) fn corner(composer: &Composer) -> impl IntoElement + use<> {
    let corner = composer.corner.clone();
    canvas(
        move |bounds, _, _| corner.set(bounds.top_right()),
        |_, (), _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}
