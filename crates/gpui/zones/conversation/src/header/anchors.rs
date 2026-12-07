use std::{cell::Cell, rc::Rc};

use gpui::{Pixels, Point};

#[derive(Clone, Default)]
pub struct HeaderAnchors {
    pub threads: Rc<Cell<Point<Pixels>>>,
    pub pins: Rc<Cell<Point<Pixels>>>,
}
