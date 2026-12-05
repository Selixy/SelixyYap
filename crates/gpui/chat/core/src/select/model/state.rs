use std::{cmp::Ordering, collections::HashMap, rc::Rc};

use gpui::{Bounds, EntityId, FocusHandle, Pixels, Point, SharedString};

use super::{Block, Copying, Grain, Pos, Unit};

pub(crate) struct State {
    pub(crate) anchor: Option<Unit>,
    pub(crate) head: Option<Unit>,
    pub(crate) grain: Grain,
    pub(crate) dragging: bool,
    pub(crate) pointer: Point<Pixels>,
    pub(crate) blocks: Vec<Block>,
    pub(crate) order: Vec<SharedString>,
    pub(crate) ranks: HashMap<SharedString, usize>,
    pub(crate) provider: Option<Copying>,
    pub(crate) focus: FocusHandle,
    pub(crate) view: Option<EntityId>,
}

fn gap(point: f32, low: f32, high: f32) -> f32 {
    (low - point).max(point - high).max(0.0)
}

fn distance(bounds: &Bounds<Pixels>, point: Point<Pixels>) -> (f32, f32) {
    let (left, top) = (bounds.left().into(), bounds.top().into());
    let (right, bottom) = (bounds.right().into(), bounds.bottom().into());
    (
        gap(point.y.into(), top, bottom),
        gap(point.x.into(), left, right),
    )
}

impl State {
    pub(crate) fn new(focus: FocusHandle) -> Self {
        Self {
            anchor: None,
            head: None,
            grain: Grain::Char,
            dragging: false,
            pointer: Point::default(),
            blocks: Vec::new(),
            order: Vec::new(),
            ranks: HashMap::new(),
            provider: None,
            focus,
            view: None,
        }
    }

    pub(crate) fn rank(&self, pos: &Pos) -> usize {
        self.ranks
            .get(&pos.key.owner)
            .copied()
            .unwrap_or(usize::MAX)
    }

    pub(crate) fn before(&self, a: &Pos, b: &Pos) -> bool {
        let ranks = (self.rank(a), self.rank(b));
        (ranks.0, &a.key, a.offset) < (ranks.1, &b.key, b.offset)
    }

    pub(crate) fn unit_at(&self, point: Point<Pixels>) -> Option<Unit> {
        let block = self
            .blocks
            .iter()
            .rev()
            .find(|block| block.bounds.contains(&point))
            .or_else(|| {
                self.blocks.iter().min_by(|a, b| {
                    let (near, far) = (distance(&a.bounds, point), distance(&b.bounds, point));
                    near.partial_cmp(&far).unwrap_or(Ordering::Equal)
                })
            })?;
        let index = block.flow.nearest(point);
        let range = self.grain.unit(block.flow.as_ref(), index);
        let at = |offset| Pos {
            key: block.key.clone(),
            offset,
        };
        Some(Unit {
            start: at(range.start),
            end: at(range.end),
            flow: Rc::clone(&block.flow),
        })
    }
}
