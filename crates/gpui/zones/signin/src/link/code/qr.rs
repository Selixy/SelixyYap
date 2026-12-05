use std::rc::Rc;

use gpui::{Bounds, IntoElement, Styled, canvas, fill, point, px, size};
use qrcode::{Color, QrCode};
use selixyyap_gpui_kit::{auth_box, rgb_color};

pub(super) const LIGHT: u32 = 0xffffff;
pub(super) const DARK: u32 = 0x000000;

pub(crate) struct Qr {
    width: usize,
    modules: Vec<Color>,
}

impl Qr {
    pub(crate) fn of(address: &str) -> Option<Self> {
        let code = QrCode::new(address.as_bytes()).ok()?;
        Some(Self {
            width: code.width(),
            modules: code.to_colors(),
        })
    }

    pub(super) fn picture(self: Rc<Self>) -> impl IntoElement {
        let target = auth_box::QR_BOX - 2.0 * auth_box::QR_INSET;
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
                    window.paint_quad(fill(module, rgb_color(DARK)));
                }
            },
        )
        .flex_none()
        .size(side)
    }
}
