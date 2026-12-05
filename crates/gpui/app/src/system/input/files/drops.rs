use std::sync::Arc;

use gpui::{Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Window, div};
use selixyyap_core::{chat::Refusal, i18n::tr};
use selixyyap_desktop_transfer::PastedFolder;
use selixyyap_gpui_kit::{Button, Modal};
use selixyyap_gpui_session::Session;

pub struct FileDrops {
    pub(super) session: Entity<Session>,
    pub(super) aside: FocusHandle,
    pub(super) pasted: Arc<PastedFolder>,
    pub(super) passes: bool,
    pub(super) refusal: Option<Refusal>,
}

impl FileDrops {
    pub fn new(session: Entity<Session>, cx: &mut Context<'_, Self>) -> Self {
        Self {
            session,
            aside: cx.focus_handle(),
            pasted: Arc::default(),
            passes: false,
            refusal: None,
        }
    }

    fn understood(&mut self, cx: &mut Context<'_, Self>) {
        self.refusal = None;
        cx.notify();
    }
}

impl Render for FileDrops {
    fn render(&mut self, _: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let Some(refusal) = &self.refusal else {
            return div().into_any_element();
        };
        let (dismissed, clicked) = (cx.entity(), cx.entity());
        Modal::new("upload-refusal")
            .title(refusal.title().to_owned())
            .on_dismiss(move |_, cx| dismissed.update(cx, Self::understood))
            .footer(
                Button::new("upload-understood", tr("uploads.got_it"))
                    .on_click(move |_, _, cx| clicked.update(cx, Self::understood)),
            )
            .child(refusal.help())
            .into_any_element()
    }
}
