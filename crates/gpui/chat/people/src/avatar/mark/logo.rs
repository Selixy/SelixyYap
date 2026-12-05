use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Arc,
};

use gpui::{
    AnyElement, App, Div, Global, Hsla, IntoElement, ParentElement, Styled, div, img, px, relative,
};
use selixyyap_core::network::Network;
use selixyyap_gpui_kit::{color, theme};
use selixyyap_look::{dot_frame, dot_metrics};

use super::frame::place;

const EXTENSIONS: [&str; 2] = ["svg", "png"];
const STAND_IN_RATIO: f32 = 0.7;

#[derive(Default)]
struct Logos {
    folder: PathBuf,
    found: HashMap<&'static str, Option<Arc<Path>>>,
}

impl Global for Logos {}

pub fn set_logos(cx: &mut App, folder: PathBuf) {
    cx.set_global(Logos {
        folder,
        found: HashMap::new(),
    });
}

fn file(network: Network, cx: &mut App) -> Option<Arc<Path>> {
    let logos = cx.default_global::<Logos>();
    if logos.folder.as_os_str().is_empty() {
        return None;
    }
    let stem = logos.folder.join(network.logo_name());
    logos
        .found
        .entry(network.logo_name())
        .or_insert_with(|| {
            EXTENSIONS
                .iter()
                .map(|extension| stem.with_extension(extension))
                .find(|path| path.is_file())
                .map(Arc::from)
        })
        .clone()
}

fn stand_in(network: Network, side: f32, cx: &App) -> AnyElement {
    let colors = theme(cx);
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(color(colors.avatar))
        .text_color(color(colors.text))
        .text_size(px(side * STAND_IN_RATIO))
        .line_height(relative(1.0))
        .children(network.label().get(..1))
        .into_any_element()
}

pub(crate) fn logo_mark(network: Network, avatar: f32, ground: Hsla, cx: &mut App) -> Div {
    let (side, stroke, _) = dot_metrics(avatar as u32);
    let (side, stroke) = (side as f32, stroke as f32);
    let picture = match file(network, cx) {
        Some(path) => img(path).size_full().into_any_element(),
        None => stand_in(network, side, cx),
    };
    place(dot_frame(avatar, None))
        .rounded_full()
        .bg(ground)
        .child(
            div()
                .absolute()
                .left(px(stroke))
                .top(px(stroke))
                .size(px(side))
                .child(picture),
        )
}
