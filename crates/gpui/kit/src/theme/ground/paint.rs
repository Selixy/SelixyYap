use std::sync::Arc;

use gpui::{
    Background, Bounds, ColorSpace, Corners, Hsla, Pixels, Rgba, Window, fill, linear_color_stop,
    linear_gradient,
};
use selixyyap_theme::{backdrop, gradient::Gradient};

use super::Level;

pub struct Paint {
    angle: f32,
    stops: Vec<(Hsla, f32)>,
}

fn hsla(colour: backdrop::Rgba) -> Hsla {
    Rgba {
        r: colour.r,
        g: colour.g,
        b: colour.b,
        a: 1.0,
    }
    .into()
}

pub fn backgrounds(angle: f32, stops: &[(Hsla, f32)]) -> Vec<Background> {
    let stop = |(colour, at): (Hsla, f32)| linear_color_stop(colour, at);
    let &[first, second, ..] = stops else {
        return stops
            .first()
            .map(|(colour, _)| (*colour).into())
            .into_iter()
            .collect();
    };
    let base = linear_gradient(angle, stop(first), stop(second)).color_space(ColorSpace::Srgb);
    let laid = stops.windows(2).skip(1).map(|pair| {
        let (from, to) = (pair[0], pair[1]);
        linear_gradient(angle, stop((to.0.opacity(0.0), from.1)), stop(to))
            .color_space(ColorSpace::Srgb)
    });
    std::iter::once(base).chain(laid).collect()
}

impl Paint {
    pub fn new(gradient: &Gradient, level: Level) -> Arc<Self> {
        let opacity = level.opacity(&gradient.overlays);
        let overlay = gradient.overlay.into();
        let stops = gradient
            .stops
            .iter()
            .map(|(colour, at)| {
                (
                    hsla(backdrop::laid((*colour).into(), overlay, opacity)),
                    *at,
                )
            })
            .collect();
        Arc::new(Self {
            angle: gradient.angle,
            stops,
        })
    }

    pub fn paint(&self, bounds: Bounds<Pixels>, corners: Corners<Pixels>, window: &mut Window) {
        self.paint_faded(bounds, corners, 1.0, window);
    }

    pub fn paint_faded(
        &self,
        bounds: Bounds<Pixels>,
        corners: Corners<Pixels>,
        alpha: f32,
        window: &mut Window,
    ) {
        let size = window.viewport_size();
        let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let centre = (
            f32::from(bounds.origin.x) + width / 2.0,
            f32::from(bounds.origin.y) + height / 2.0,
        );
        let screen = (f32::from(size.width), f32::from(size.height));
        let (x, y) = backdrop::direction(self.angle);
        let (kx, ky) = if width > height {
            (1.0, height / width)
        } else {
            (width / height.max(f32::EPSILON), 1.0)
        };
        let angle = (x / kx).atan2(-y / ky).to_degrees();
        let span = if x.abs() > y.abs() { width } else { height };
        let scale = backdrop::length(self.angle, screen.0, screen.1) / span.max(f32::EPSILON);
        let middle = backdrop::fraction(self.angle, screen, centre);
        let stops: Vec<(Hsla, f32)> = self
            .stops
            .iter()
            .map(|(colour, at)| (colour.opacity(alpha), (at - middle) * scale + 0.5))
            .collect();
        for background in backgrounds(angle, &stops) {
            window.paint_quad(fill(bounds, background).corner_radii(corners));
        }
    }
}
