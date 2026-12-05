use std::time::Duration;

use gpui::{App, Global, SharedString, Task};

pub const HOVER_DWELL: Duration = Duration::from_millis(150);

#[derive(Default)]
struct Dwelling {
    place: Option<(SharedString, Task<()>)>,
}

impl Global for Dwelling {}

pub fn dwell(
    cx: &mut App,
    place: SharedString,
    over: bool,
    then: impl FnOnce(&mut App) + 'static,
) {
    let dwelling = cx.default_global::<Dwelling>();
    if !over {
        if dwelling
            .place
            .as_ref()
            .is_some_and(|(held, _)| *held == place)
        {
            dwelling.place = None;
        }
        return;
    }
    if dwelling
        .place
        .as_ref()
        .is_some_and(|(held, _)| *held == place)
    {
        return;
    }
    let task = cx.spawn(async move |cx| {
        cx.background_executor().timer(HOVER_DWELL).await;
        let _ = cx.update(|cx| {
            cx.default_global::<Dwelling>().place = None;
            then(cx);
        });
    });
    cx.default_global::<Dwelling>().place = Some((place, task));
}
