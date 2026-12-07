use gpui::{Pixels, Point, Window};
use selixyyap_side::{is_click, zoomed_at};

use super::Zoom;

fn pair(point: Point<Pixels>) -> (f32, f32) {
    (f32::from(point.x), f32::from(point.y))
}

impl Zoom {
    pub fn press(&mut self, position: Point<Pixels>) {
        self.press = Some((position, position));
    }

    pub fn drag(&mut self, position: Point<Pixels>, fitted: (f32, f32), window: &Window) -> bool {
        let Some((down, last)) = self.press else {
            return false;
        };
        self.press = Some((down, position));
        self.pan(pair(position - last), fitted, window)
    }

    pub fn release(&mut self, position: Point<Pixels>, fitted: (f32, f32), window: &Window) {
        let press = self.press.take();
        if !self.zoomed {
            let view = window.viewport_size();
            let view = (f32::from(view.width), f32::from(view.height));
            self.set_zoomed(true);
            self.move_to(zoomed_at(pair(position), fitted, view), self.still);
        } else if press.is_some_and(|(down, _)| is_click(pair(down), pair(position))) {
            self.set_zoomed(false);
        }
    }

    pub fn leave(&mut self) {
        self.press = None;
    }
}
