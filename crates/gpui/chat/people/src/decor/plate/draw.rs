use std::sync::Arc;

use gpui::{
    Div, InteractiveElement, ObjectFit, ParentElement, RenderImage, SharedString, Styled,
    StyledImage, div, img, linear_color_stop, linear_gradient, px, relative,
};
use selixyyap_gpui_kit::rgb_color;
use selixyyap_profile::{
    PLATE_ACCOUNT_STRENGTH, PLATE_STRENGTH, account_ramp, plate_end, plate_ramp,
};

pub struct PlateLook {
    pub picture: Arc<RenderImage>,
    pub palette: Option<u32>,
    pub group: SharedString,
    pub selected: bool,
    pub account: bool,
    pub dim: f32,
    pub radius: f32,
    pub size: (f32, f32),
    pub at: (f32, f32),
}

fn segment(base: gpui::Hsla, (from, from_alpha): (f32, f32), (to, to_alpha): (f32, f32)) -> Div {
    div()
        .absolute()
        .top_0()
        .h_full()
        .left(relative(from))
        .w(relative(to - from))
        .bg(linear_gradient(
            90.,
            linear_color_stop(base.opacity(from_alpha), 0.),
            linear_color_stop(base.opacity(to_alpha), 1.),
        ))
}

fn tint(rgb: u32, ramp: &[(f32, f32)], look: &PlateLook) -> Div {
    let base = rgb_color(rgb);
    let last = ramp.len() - 2;
    let round = px(look.radius);
    let segments = ramp.windows(2).enumerate().map(|(index, pair)| {
        let dimmed = |(at, alpha): (f32, f32)| (at, alpha * look.dim);
        let drawn = segment(base, dimmed(pair[0]), dimmed(pair[1]));
        let left = if index == 0 { round } else { px(0.) };
        let right = if index == last { round } else { px(0.) };
        drawn.rounded_l(left).rounded_r(right)
    });
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .children(segments)
}

fn picture(look: &PlateLook) -> impl gpui::IntoElement {
    let (width, height) = look.size;
    let size = look.picture.size(0);
    let ratio = i32::from(size.width) as f32 / i32::from(size.height).max(1) as f32;
    let (rest, hot) = if look.account {
        PLATE_ACCOUNT_STRENGTH
    } else {
        PLATE_STRENGTH
    };
    let image = img(Arc::clone(&look.picture))
        .absolute()
        .right_0()
        .top_0()
        .w(px((height * ratio).min(width)))
        .h(px(height))
        .object_fit(ObjectFit::Cover)
        .rounded(px(look.radius));
    if look.selected {
        return image.opacity(hot * look.dim);
    }
    image
        .opacity(rest * look.dim)
        .group_hover(look.group.clone(), move |style| style.opacity(hot * look.dim))
}

pub fn plate(look: PlateLook) -> Div {
    let (width, height) = look.size;
    let base = div()
        .absolute()
        .left(px(look.at.0))
        .top(px(look.at.1))
        .w(px(width))
        .h(px(height))
        .child(picture(&look));
    let Some(rgb) = look.palette else {
        return base;
    };
    if look.account {
        return base.child(tint(rgb, &account_ramp(), &look));
    }
    let rest = tint(rgb, &plate_ramp(plate_end(false, look.selected)), &look);
    if look.selected {
        return base.child(rest);
    }
    let hot = tint(rgb, &plate_ramp(plate_end(true, false)), &look);
    base.child(rest.group_hover(look.group.clone(), |style| style.opacity(0.)))
        .child(hot.opacity(0.).group_hover(look.group.clone(), |style| style.opacity(1.)))
}
