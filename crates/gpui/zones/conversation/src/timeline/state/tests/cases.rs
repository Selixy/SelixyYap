//! Tests: the list keeps the row at the top of the view while rows change under a scroll.
//! Rows are 20px tall in a 100px view.

use gpui::TestAppContext;

use super::{at, go, paint, painted, swipe_up};

#[gpui::test]
fn replacing_the_top_row_keeps_the_view_through_the_next_scroll(cx: &mut TestAppContext) {
    let (state, cx) = painted(cx);
    go(&state, 20, 15.0);
    paint(&state, cx);
    state.splice(20..21, 1);
    go(&state, 20, 15.0);
    swipe_up(cx, 3.0);
    at(&state, 20, 12.0);
}

#[gpui::test]
fn a_page_inserted_above_keeps_the_view_through_the_next_scroll(cx: &mut TestAppContext) {
    let (state, cx) = painted(cx);
    go(&state, 20, 15.0);
    paint(&state, cx);
    swipe_up(cx, 3.0);
    state.splice(0..0, 50);
    swipe_up(cx, 3.0);
    at(&state, 70, 9.0);
}

#[gpui::test]
fn a_one_for_one_splice_of_the_top_row_keeps_its_offset(cx: &mut TestAppContext) {
    let (state, cx) = painted(cx);
    go(&state, 20, 15.0);
    paint(&state, cx);
    state.splice(20..21, 1);
    at(&state, 20, 15.0);
    swipe_up(cx, 3.0);
    at(&state, 20, 12.0);
}

#[gpui::test]
fn rows_released_above_the_view_keep_the_view_through_the_next_scroll(cx: &mut TestAppContext) {
    let (state, cx) = painted(cx);
    go(&state, 40, 15.0);
    paint(&state, cx);
    state.splice(0..30, 0);
    swipe_up(cx, 3.0);
    at(&state, 10, 12.0);
}
