use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use gpui::{App, Task, Window};
use selixyyap_core::application::ProfileView;

#[derive(Default)]
pub struct Wake {
    due: Option<Instant>,
    task: Option<Task<()>>,
}

pub type Waker = Rc<RefCell<Wake>>;

pub struct Run {
    view: Arc<ProfileView>,
    pub began: Instant,
    wake: Waker,
    pub hovered: Rc<Cell<Option<bool>>>,
}

impl Run {
    pub fn new(view: &Arc<ProfileView>) -> Self {
        Self {
            view: Arc::clone(view),
            began: Instant::now(),
            wake: Waker::default(),
            hovered: Rc::default(),
        }
    }

    pub fn is_for(&self, view: &Arc<ProfileView>) -> bool {
        Arc::ptr_eq(&self.view, view)
    }

    pub fn waker(&self) -> Waker {
        Rc::clone(&self.wake)
    }
}

pub fn arm(wake: &Waker, wait: Duration, window: &mut Window, cx: &mut App) {
    let now = Instant::now();
    let mut held = wake.borrow_mut();
    if held.due.is_some_and(|due| due > now) {
        return;
    }
    let view = window.current_view();
    held.due = Some(now + wait);
    held.task = Some(window.spawn(cx, async move |cx| {
        cx.background_executor().timer(wait).await;
        cx.update(|_, cx| cx.notify(view)).ok();
    }));
}
