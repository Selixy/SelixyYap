use gpui::{App, AppContext, Context, Entity, Global, Task};
use selixyyap_desktop_update::{build_info::BuildInfo, install::Prepared};
use selixyyap_gpui_session::Session;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    Downloading,
    Ready,
}

pub(super) enum Stage {
    Idle,
    Downloading,
    Downloaded { tag: String, prepared: Prepared },
    Manually { page: String },
    Leaving,
}

pub struct Updates {
    pub(super) session: Entity<Session>,
    pub(super) build: BuildInfo<'static>,
    pub(super) stage: Stage,
    pub(super) wanted: bool,
    pub(super) _beat: Task<()>,
}

struct Watching(Entity<Updates>);

impl Global for Watching {}

pub fn updates(cx: &App) -> Option<Entity<Updates>> {
    cx.try_global::<Watching>().map(|kept| kept.0.clone())
}

impl Updates {
    pub fn start(session: Entity<Session>, build: BuildInfo<'static>, cx: &mut App) {
        let updates = cx.new(|cx| {
            cx.observe(&session, Self::follow).detach();
            cx.on_app_quit(Self::quitting).detach();
            Self {
                wanted: Self::asked(&session, cx),
                session,
                build,
                stage: Stage::Idle,
                _beat: Self::beat(cx),
            }
        });
        cx.set_global(Watching(updates));
    }

    pub fn shown(&self) -> Option<Shown> {
        match self.stage {
            Stage::Idle | Stage::Leaving => None,
            Stage::Downloading => Some(Shown::Downloading),
            Stage::Downloaded { .. } | Stage::Manually { .. } => Some(Shown::Ready),
        }
    }

    pub(super) fn put(&mut self, stage: Stage, cx: &mut Context<'_, Self>) {
        if let Stage::Downloaded { prepared, .. } = std::mem::replace(&mut self.stage, stage) {
            prepared.discard();
        }
        cx.notify();
    }
}
