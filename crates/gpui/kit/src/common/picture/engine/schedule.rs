use std::time::{Duration, Instant};

use gpui::{App, ElementId, Task, Window};

const SAME_INSTANT: Duration = Duration::from_millis(1);

struct Wake {
    due: Instant,
    _task: Task<()>,
}

fn still_serves(due: Instant, now: Instant, wait: Duration) -> bool {
    due > now && due <= now + wait + SAME_INSTANT
}

pub(super) fn schedule(id: ElementId, wait: Duration, window: &mut Window, cx: &App) {
    let now = Instant::now();
    let view = window.current_view();
    window.with_global_id(id, |global, window| {
        window.with_element_state::<Wake, _>(global, |kept, window| {
            let wake = match kept {
                Some(wake) if still_serves(wake.due, now, wait) => wake,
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

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::still_serves;

    #[test]
    fn a_later_wake_gives_way_to_a_faster_picture_under_the_same_id() {
        let now = Instant::now();
        let ms = Duration::from_millis;
        assert!(still_serves(now + ms(20), now, ms(100)));
        assert!(!still_serves(now + ms(100), now, ms(20)));
        assert!(!still_serves(now, now, ms(20)));
    }
}
