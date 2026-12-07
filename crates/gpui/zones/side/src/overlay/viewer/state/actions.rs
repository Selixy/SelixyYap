use gpui::{Context, Window};
use selixyyap_core::application::Action;
use selixyyap_side::suggested_name;

use super::{Kind, Shown, Viewer};

impl Viewer {
    pub(in crate::overlay::viewer) fn dispatch(
        &mut self,
        action: Action,
        cx: &mut Context<'_, Self>,
    ) {
        self.session
            .update(cx, |session, cx| session.dispatch(action, cx));
    }

    pub(super) fn start(&mut self, shown: &Shown, window: &mut Window, cx: &mut Context<'_, Self>) {
        let item = shown.item.clone();
        let index = shown.index;
        let voice = self.session.read(cx).state().voice_message.as_ref();
        let sounding = voice.is_some_and(|voice| voice.item == item && voice.playing);
        match shown.kind {
            Kind::Picture => self.dispatch(Action::ViewImage { item, index }, cx),
            Kind::Video => self.play(window, cx),
            Kind::Voice if !sounding => self.dispatch(Action::ToggleVoiceMessage(item), cx),
            Kind::Voice | Kind::File => {}
        }
    }

    pub(in crate::overlay::viewer) fn save(&mut self, cx: &mut Context<'_, Self>) {
        if let Some(Shown { item, index, .. }) = self.shown.clone() {
            self.save_file(item, index, cx);
        }
    }

    pub(super) fn save_file(&mut self, item: String, index: usize, cx: &mut Context<'_, Self>) {
        let state = self.session.read(cx).state();
        let attachment = state
            .message(&item)
            .and_then(|message| message.attachments.get(index));
        let Some(name) = attachment.map(|attachment| suggested_name(&attachment.name)) else {
            return;
        };
        let folder = directories::UserDirs::new()
            .and_then(|folders| folders.download_dir().map(ToOwned::to_owned))
            .unwrap_or_else(std::env::temp_dir);
        let chosen = cx.prompt_for_new_path(&folder, Some(&name));
        let session = self.session.clone();
        cx.spawn(async move |_, cx| {
            let path = match chosen.await {
                Ok(Ok(Some(path))) => path,
                Ok(Err(error)) => {
                    tracing::warn!(%error, "could not open the save dialog");
                    return;
                }
                Ok(Ok(None)) | Err(_) => return,
            };
            let action = Action::SaveAttachment { item, index, path };
            let sent = session.update(cx, |session, cx| session.dispatch(action, cx));
            if let Err(error) = sent {
                tracing::debug!(%error, "the window closed before the file was saved");
            }
        })
        .detach();
    }
}
