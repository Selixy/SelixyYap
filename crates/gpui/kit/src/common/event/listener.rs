use std::rc::Rc;

use gpui::{App, Window};

pub type Listener<E> = Rc<dyn Fn(&E, &mut Window, &mut App)>;

pub type Dismiss = Rc<dyn Fn(&mut Window, &mut App)>;
