use gpui::{
    Context, IntoElement, ParentElement, Render, Styled, Window, px,
};
use selixyyap_call::soundboard_note;
use selixyyap_chat::Surface;
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Scrollbar, Scroller, floating_surface, metrics};
use selixyyap_gpui_session::Session;

use super::{SoundBoard, sound::sound_row};
use crate::common::{heading, note};

const WIDTH: f32 = 320.0;
const LIST_HEIGHT: f32 = 400.0;

impl Render for SoundBoard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        Session::sync_later(&self.session, window);
        let pictures = Session::chat(&self.session, Surface::default(), cx).pictures;
        let voice = &self.session.read(cx).state().voice;
        let refused = soundboard_note(voice);
        let groups = voice.soundboard.clone().unwrap_or_default();
        let mut list = Scroller::new("call-sounds")
            .bar(Scrollbar::ThinFade)
            .max_h(px(LIST_HEIGHT));
        for group in groups.iter() {
            list = list.child(heading(group.name.to_uppercase(), cx));
            for sound in &group.sounds {
                let how = (refused.is_some(), &pictures);
                list = list.child(sound_row(&self.session, sound, how, cx));
            }
        }
        let loading = groups
            .is_empty()
            .then(|| note(tr("call.soundboard.loading_sounds"), cx));
        floating_surface(cx)
            .w(px(WIDTH))
            .flex()
            .flex_col()
            .p(px(metrics::SPACE_XS))
            .gap(px(metrics::SPACE_XXS))
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .child(heading(tr("common.soundboard"), cx))
            .children(refused.map(|refused| note(refused, cx)))
            .children(loading)
            .child(list)
    }
}
