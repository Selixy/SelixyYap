// The sidebar's width, shared by the views that depend on it; kept in layout.json on release.
use std::path::PathBuf;

use gpui::{App, AppContext, Context, Entity, Global};
use selixyyap_gpui_kit::metrics;
use selixyyap_gpui_session::Session;

pub struct Width {
    value: f32,
    root: PathBuf,
    drag: Option<(f32, f32)>,
}

struct Shared(Entity<Width>);

impl Global for Shared {}

fn clamped(value: f32) -> f32 {
    value.clamp(metrics::SIDEBAR_MIN_WIDTH, metrics::SIDEBAR_MAX_WIDTH)
}

impl Width {
    pub fn shared(session: &Entity<Session>, cx: &mut App) -> Entity<Self> {
        if let Some(shared) = cx.try_global::<Shared>() {
            return shared.0.clone();
        }
        let session = session.read(cx);
        let kept = session.layout().sidebar_width;
        let width = Self {
            value: clamped(kept.unwrap_or(metrics::SIDEBAR_DEFAULT_WIDTH)),
            root: session.root().to_path_buf(),
            drag: None,
        };
        let entity = cx.new(|_| width);
        cx.set_global(Shared(entity.clone()));
        entity
    }

    pub fn value(&self) -> f32 {
        self.value
    }

    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }

    pub fn begin(&mut self, pointer: f32, cx: &mut Context<'_, Self>) {
        self.drag = Some((pointer, self.value));
        cx.notify();
    }

    pub fn follow(&mut self, pointer: f32, cx: &mut Context<'_, Self>) {
        let Some((start, from)) = self.drag else {
            return;
        };
        let value = clamped(from + pointer - start);
        if value != self.value {
            self.value = value;
            cx.notify();
        }
    }

    pub fn finish(&mut self, cx: &mut Context<'_, Self>) {
        let Some((_, from)) = self.drag.take() else {
            return;
        };
        if from != self.value {
            selixyyap_layout::store(&self.root, "sidebar_width", self.value);
        }
        cx.notify();
    }
}

pub fn sidebar_width(cx: &App) -> f32 {
    cx.try_global::<Shared>()
        .map_or(metrics::SIDEBAR_DEFAULT_WIDTH, |shared| shared.0.read(cx).value)
}
