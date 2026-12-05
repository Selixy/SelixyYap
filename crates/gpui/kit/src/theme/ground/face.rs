use gpui::{
    App, Bounds, Corners, Div, Hsla, IntoElement, ParentElement, Pixels, Styled, canvas, div, fill,
    linear_color_stop, linear_gradient, point, px, size,
};
use selixyyap_theme::{gradient::Gradient, theme::Colour};

use super::{Chosen, Level, paint::backgrounds};
use crate::theme::{color, metrics};

pub fn gradient_layers(gradient: &Gradient) -> Vec<Div> {
    let stops: Vec<(Hsla, f32)> = gradient
        .stops
        .iter()
        .map(|(colour, at)| (color(*colour), *at))
        .collect();
    backgrounds(gradient.angle, &stops)
        .into_iter()
        .map(|background| div().absolute().top_0().left_0().size_full().bg(background))
        .collect()
}

pub fn ground(cx: &App, level: Level, fallback: Colour) -> Div {
    framed_ground(cx, level, fallback, Corners::default(), [0.0; 4])
}

pub fn rounded_ground(
    cx: &App,
    level: Level,
    fallback: Colour,
    corners: Corners<Pixels>,
) -> Div {
    framed_ground(cx, level, fallback, corners, [0.0; 4])
}

pub fn framed_ground(
    cx: &App,
    level: Level,
    fallback: Colour,
    corners: Corners<Pixels>,
    borders: [f32; 4],
) -> Div {
    let Some(paint) = Chosen::grounds(cx).map(|grounds| grounds[level as usize].clone()) else {
        return div().bg(color(fallback));
    };
    let [top, right, bottom, left] = borders.map(|border| px(-border));
    let layer = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| paint.paint(bounds, corners, window),
    )
    .absolute()
    .top(top)
    .right(right)
    .bottom(bottom)
    .left(left);
    div().relative().child(layer)
}

pub fn bottom_fade(cx: &App, level: Level, fallback: Colour) -> impl IntoElement {
    let paint = Chosen::grounds(cx).map(|grounds| grounds[level as usize].clone());
    let flat = color(fallback);
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let Some(paint) = &paint else {
                let ramp = linear_gradient(
                    180.0,
                    linear_color_stop(flat.opacity(0.0), 0.0),
                    linear_color_stop(flat, 1.0),
                );
                window.paint_quad(fill(bounds, ramp));
                return;
            };
            let rows = f32::from(bounds.size.height).round() as u32;
            for row in 0..rows {
                let strip = Bounds::new(
                    point(bounds.origin.x, bounds.origin.y + px(row as f32)),
                    size(bounds.size.width, px(1.0)),
                );
                let alpha = (row as f32 + 0.5) / rows as f32;
                paint.paint_faded(strip, Corners::default(), alpha, window);
            }
        },
    )
    .absolute()
    .bottom_0()
    .left_0()
    .right_0()
    .h(px(metrics::SCROLL_FADE_HEIGHT))
}
