use std::time::{Duration, Instant};

use gpui::{App, ElementId, Task, Window};

struct Wake {
    due: Instant,
    _task: Task<()>,
}

pub(super) fn schedule(id: ElementId, wait: Duration, window: &mut Window, cx: &mut App) {
    let now = Instant::now();
    let view = window.current_view();
    window.with_global_id(id, |global, window| {
        window.with_element_state::<Wake, _>(global, |kept, window| {
            let wake = match kept {
                Some(wake) if wake.due > now => wake,
                _ => Wake {
                    due: now + wait,
                    _task: window.spawn(cx, async move |cx| {
                        cx.background_executor().timer(wait).await;
                        cx.update(|_, cx| cx.notify(view)).ok();
                    }),
                },
            };
            ((), wake)
        })
    });
}
