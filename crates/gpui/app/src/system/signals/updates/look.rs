use std::time::Duration;

use gpui::{App, Context, Entity, Task};
use selixyyap_desktop_update::{
    Release,
    build_info::Channel,
    install::{Target, fetch},
};
use selixyyap_gpui_session::Session;

use super::{
    find::{Found, find},
    model::{Stage, Updates},
};

const LOOK_EVERY: Duration = Duration::from_secs(6 * 60 * 60);

impl Updates {
    pub(super) fn asked(session: &Entity<Session>, cx: &App) -> bool {
        let prefs = &session.read(cx).layout().prefs;
        prefs.check_for_updates.unwrap_or(true)
    }

    pub(super) fn beat(cx: &Context<'_, Self>) -> Task<()> {
        cx.spawn(async move |updates, cx| {
            while updates.update(cx, Self::look).is_ok() {
                cx.background_executor().timer(LOOK_EVERY).await;
            }
        })
    }

    pub(super) fn follow(&mut self, session: Entity<Session>, cx: &mut Context<'_, Self>) {
        let wanted = Self::asked(&session, cx);
        if self.wanted == wanted {
            return;
        }
        self.wanted = wanted;
        if wanted {
            self.look(cx);
        } else if !matches!(self.stage, Stage::Downloading | Stage::Leaving) {
            self.put(Stage::Idle, cx);
        }
    }

    fn look(&mut self, cx: &mut Context<'_, Self>) {
        let busy = matches!(self.stage, Stage::Downloading | Stage::Leaving);
        if !self.wanted || busy || self.build.channel() == Channel::Development {
            return;
        }
        let session = self.session.read(cx);
        let prefs = &session.layout().prefs;
        let looking = find(
            self.build,
            prefs.update_nightlies,
            prefs.skipped_update.clone(),
        );
        let looking = session.runtime().spawn(looking);
        cx.spawn(async move |updates, cx| {
            let found = match looking.await {
                Ok(Ok(found)) => found,
                Ok(Err(error)) => {
                    tracing::info!(error, "could not look for a newer SelixyYap");
                    return;
                }
                Err(_) => return,
            };
            let _ = updates.update(cx, |updates, cx| updates.found(found, cx));
        })
        .detach();
    }

    fn found(&mut self, found: Found, cx: &mut Context<'_, Self>) {
        if !self.wanted || matches!(self.stage, Stage::Downloading | Stage::Leaving) {
            return;
        }
        match found {
            Found::Nothing => {}
            Found::Page { page } => self.put(Stage::Manually { page }, cx),
            Found::Update { release, target } => {
                let kept =
                    matches!(&self.stage, Stage::Downloaded { tag, .. } if *tag == release.tag);
                if !kept {
                    self.download(*release, target, cx);
                }
            }
        }
    }

    fn download(&mut self, release: Release, target: Target, cx: &mut Context<'_, Self>) {
        self.put(Stage::Downloading, cx);
        let tag = release.tag.clone();
        tracing::info!(tag, "downloading a newer SelixyYap");
        let session = self.session.read(cx);
        let fetching = session.runtime().spawn(fetch(release, target));
        cx.spawn(async move |updates, cx| {
            let stage = match fetching.await {
                Ok(Ok(prepared)) => Stage::Downloaded { tag, prepared },
                Ok(Err(error)) => {
                    tracing::warn!(error, "could not download the newer SelixyYap");
                    Stage::Idle
                }
                Err(_) => Stage::Idle,
            };
            let _ = updates.update(cx, |updates, cx| {
                updates.put(stage, cx);
                if !updates.wanted {
                    updates.put(Stage::Idle, cx);
                }
            });
        })
        .detach();
    }
}
