use std::rc::Rc;

use crate::rgb_color;
use gpui::{Bounds, IntoElement, Styled, canvas, fill, point, px, size};
use qrcode::{Color, QrCode};

pub const QR_LIGHT: u32 = 0xffffff;
pub const QR_DARK: u32 = 0x000000;

pub struct Qr {
    width: usize,
    modules: Vec<Color>,
}

impl Qr {
    pub fn of(address: &str) -> Option<Self> {
        let code = QrCode::new(address.as_bytes()).ok()?;
        Some(Self {
            width: code.width(),
            modules: code.to_colors(),
        })
    }

    pub fn picture(self: Rc<Self>, target: f32) -> impl IntoElement {
        let scale = target / self.width as f32;
        let side = px(target);
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let dark = self
                    .modules
                    .iter()
                    .enumerate()
                    .filter(|(_, module)| **module == Color::Dark);
                for (index, _) in dark {
                    let column = (index % self.width) as f32;
                    let line = (index / self.width) as f32;
                    let origin = bounds.origin + point(px(column * scale), px(line * scale));
                    let module = Bounds::new(origin, size(px(scale), px(scale)));
                    window.paint_quad(fill(module, rgb_color(QR_DARK)));
                }
            },
        )
        .flex_none()
        .size(side)
    }
}
