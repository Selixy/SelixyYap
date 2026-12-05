use std::{cell::Cell, rc::Rc};

use gpui::{
    AppContext, Bounds, Context, DragMoveEvent, Empty, EntityId, EventEmitter, InteractiveElement,
    IntoElement, MouseButton, MouseDownEvent, ParentElement, Pixels, Render, SharedString,
    StatefulInteractiveElement, Styled, Window, canvas, div, px, relative,
};
use selixyyap_gpui_kit::{color, metrics, theme};

const TRACK: f32 = 8.0;
const ROW: f32 = 20.0;
const KNOB: f32 = 10.0;

pub(crate) enum SliderEvent {
    Moved(u32),
    Released(u32),
}

struct Dragged(EntityId);

pub(crate) struct Slider {
    label: SharedString,
    value: u32,
    most: u32,
    track: Rc<Cell<Bounds<Pixels>>>,
    held: bool,
}

impl EventEmitter<SliderEvent> for Slider {}

impl Slider {
    pub(crate) fn new(label: impl Into<SharedString>, value: u32, most: u32) -> Self {
        Self {
            label: label.into(),
            value: value.min(most),
            most,
            track: Rc::default(),
            held: false,
        }
    }

    fn reach(&mut self, at: Pixels, cx: &mut Context<'_, Self>) {
        let track = self.track.get();
        if track.size.width <= px(0.0) {
            return;
        }
        let share = ((at - track.origin.x) / track.size.width).clamp(0.0, 1.0);
        self.held = true;
        self.value = (share * self.most as f32).round() as u32;
        cx.emit(SliderEvent::Moved(self.value));
        cx.notify();
    }

    fn release(&mut self, cx: &mut Context<'_, Self>) {
        if std::mem::take(&mut self.held) {
            cx.emit(SliderEvent::Released(self.value));
        }
    }
}

impl Render for Slider {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let colors = theme(cx);
        let id = cx.entity_id();
        let share = self.value as f32 / self.most.max(1) as f32;
        let track = self.track.clone();
        let measure = canvas(move |bounds, _, _| track.set(bounds), |_, (), _, _| {});
        let bar = div()
            .relative()
            .w_full()
            .h(px(TRACK))
            .rounded_full()
            .bg(color(colors.sunken))
            .child(measure.absolute().size_full())
            .child(
                div()
                    .h_full()
                    .w(relative(share))
                    .rounded_full()
                    .bg(color(colors.accent)),
            )
            .child(
                div()
                    .absolute()
                    .top(px((TRACK - KNOB) / 2.0))
                    .left(relative(share))
                    .ml(px(-KNOB / 2.0))
                    .size(px(KNOB))
                    .rounded_full()
                    .bg(color(colors.text)),
            );
        div()
            .id("call-slider")
            .flex()
            .flex_col()
            .gap(px(metrics::SPACE_XXS))
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .child(self.label.clone())
            .child(
                div()
                    .id("call-slider-track")
                    .flex()
                    .items_center()
                    .h(px(ROW))
                    .cursor_pointer()
                    .child(bar)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|slider, event: &MouseDownEvent, _, cx| {
                            slider.reach(event.position.x, cx);
                        }),
                    )
                    .on_drag(Dragged(id), |_, _, _, cx| cx.new(|_| Empty))
                    .on_drag_move(cx.listener(
                        move |slider, event: &DragMoveEvent<Dragged>, _, cx| {
                            if event.drag(cx).0 == id {
                                slider.reach(event.event.position.x, cx);
                            }
                        },
                    )),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|slider, _, _, cx| slider.release(cx)),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|slider, _, _, cx| slider.release(cx)),
            )
    }
}
