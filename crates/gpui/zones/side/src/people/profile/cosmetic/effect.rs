use std::{cell::Cell, rc::Rc, sync::Arc, time::Duration};

use gpui::{
    Animation, AnimationExt, Corners, Div, ElementId, HitboxBehavior, InteractiveElement,
    IntoElement, MouseMoveEvent, ObjectFit, ParentElement, RenderImage, Stateful, Styled, canvas,
    div, ease_in_out, px,
};
use selixyyap_core::{application::ProfileView, chat::EffectAnimation};
use selixyyap_gpui_kit::{Playback, animated_with, metrics};
use selixyyap_profile::{EFFECT_FADED, layer_origin, layer_shown, time_of, wait_for_change};

use super::run::{Run, arm};
use crate::people::profile::SheetLook;

pub const SHEET: &str = "profile-sheet";
const FADE: Duration = Duration::from_millis(600);

fn placed(
    id: impl Into<ElementId>,
    image: Arc<RenderImage>,
    at: (i32, i32),
    playback: Playback,
) -> Div {
    let size = image.size(0);
    let round = px(metrics::RADIUS_SM);
    let corners = if at == (0, 0) {
        Corners {
            top_left: round,
            top_right: round,
            bottom_left: px(0.),
            bottom_right: px(0.),
        }
    } else {
        Corners::all(px(0.))
    };
    let mut layer = div()
        .absolute()
        .left(px(at.0 as f32))
        .top(px(at.1 as f32))
        .w_full();
    let ratio = i32::from(size.width) as f32 / i32::from(size.height).max(1) as f32;
    layer.style().aspect_ratio = Some(ratio);
    layer.child(animated_with(id, image, ObjectFit::Fill, corners, playback))
}

fn faded(layers: Div, hovered: Rc<Cell<Option<bool>>>) -> Div {
    let state = hovered.get();
    let watch = canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |_, hitbox, window, _| {
            window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, _| {
                let over = hitbox.is_hovered(window);
                if phase.bubble() && over != hovered.get().unwrap_or(false) {
                    hovered.set(Some(over));
                    window.refresh();
                }
            });
        },
    )
    .absolute()
    .size_full();
    let layers = match state {
        None => layers.into_any_element(),
        Some(over) => {
            let (from, to) = if over {
                (1.0, EFFECT_FADED)
            } else {
                (EFFECT_FADED, 1.0)
            };
            let fade = Animation::new(FADE).with_easing(ease_in_out);
            layers
                .with_animation(("effect-fade", usize::from(over)), fade, move |layers, done| {
                    layers.opacity(from + (to - from) * done)
                })
                .into_any_element()
        }
    };
    div().size_full().child(watch).child(layers)
}

pub fn effect_overlay(
    run: &mut Option<Run>,
    view: &Arc<ProfileView>,
    look: &SheetLook,
) -> Option<Stateful<Div>> {
    let effect = look
        .effect
        .as_ref()
        .filter(|effect| !effect.layers.is_empty())?;
    let pictures = &look.chat.pictures;
    let overlay = div()
        .id("profile-effect")
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .overflow_hidden();
    if !look.cosmetics.moving {
        *run = None;
        if effect.animation == EffectAnimation::Intermittent && !look.silent {
            return None;
        }
        let image = effect.still.as_deref().and_then(|url| pictures.get(url))?;
        let still = Playback {
            origin: None,
            plays: 0,
        };
        let overlay = overlay.group_hover(SHEET, |style| style.opacity(EFFECT_FADED));
        return Some(overlay.child(placed("effect-still", image, (0, 0), still)));
    }
    let ready = effect.layers.iter().fold(true, |ready, layer| {
        pictures.get(&layer.src).is_some() && ready
    });
    if !ready {
        *run = None;
        return None;
    }
    if !run.as_ref().is_some_and(|run| run.is_for(view)) {
        *run = Some(Run::new(view));
    }
    let run = run.as_ref()?;
    let time = time_of(run.began);
    let shown = effect
        .layers
        .iter()
        .enumerate()
        .filter(|(_, layer)| layer_shown(layer, time))
        .filter_map(|(index, layer)| {
            let image = pictures.get(&layer.src)?;
            let playback = Playback {
                origin: Some(layer_origin(layer, run.began, time)),
                plays: pictures.plays(&layer.src),
            };
            Some(placed(
                ("effect-layer", index),
                image,
                (layer.x, layer.y),
                playback,
            ))
        });
    let waker = run.waker();
    let tick = wait_for_change(effect, run.began).map(|wait| {
        canvas(
            |_, _, _| (),
            move |_, _, window, cx| arm(&waker, wait, window, cx),
        )
        .w(px(0.))
        .h(px(0.))
    });
    let layers = div().relative().size_full().children(shown);
    Some(overlay.child(faded(layers, Rc::clone(&run.hovered))).children(tick))
}
