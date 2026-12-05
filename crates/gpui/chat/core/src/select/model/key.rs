use std::rc::Rc;

use gpui::{Bounds, Pixels, SharedString};

use super::Flow;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct BlockKey {
    pub owner: SharedString,
    pub slot: u32,
    pub part: u32,
}

#[derive(Clone, Debug)]
pub struct Pos {
    pub key: BlockKey,
    pub offset: usize,
}

#[derive(Clone)]
pub struct Unit {
    pub start: Pos,
    pub end: Pos,
    pub flow: Rc<dyn Flow>,
}

pub struct Block {
    pub key: BlockKey,
    pub bounds: Bounds<Pixels>,
    pub flow: Rc<dyn Flow>,
}

pub type Provider = Rc<dyn Fn(&str) -> Option<String>>;

#[derive(Clone)]
pub struct Copying {
    pub whole: Provider,
    pub heading: Provider,
}

impl Unit {
    pub fn matches(&self, other: &Self) -> bool {
        self.start.key == other.start.key
            && self.start.offset == other.start.offset
            && self.end.key == other.end.key
            && self.end.offset == other.end.offset
    }
}
