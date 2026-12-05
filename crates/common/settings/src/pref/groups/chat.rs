use selixyyap_core::application::Action;
use selixyyap_layout::Animate;

use crate::{Desk, Effect, GROUP_SPACINGS, Pref, TEXT_SIZES, ZOOMS};

impl Desk<'_> {
    pub(in crate::pref) fn chat(&mut self, pref: Pref) -> Option<Pref> {
        let prefs = &mut self.layout.prefs;
        match pref {
            Pref::TextSize(index) => {
                let pixels = TEXT_SIZES[index.min(TEXT_SIZES.len() - 1)];
                prefs.text_size = Some(pixels);
                self.keep("text_size", pixels);
                self.tell(Effect::Rows);
            }
            Pref::GroupSpacing(index) => {
                let pixels = GROUP_SPACINGS[index.min(GROUP_SPACINGS.len() - 1)];
                prefs.message_group_spacing = Some(pixels);
                prefs.apply_spacing();
                self.keep("message_group_spacing", pixels);
                self.tell(Effect::Rows);
            }
            Pref::Zoom(index) => {
                self.tell(Effect::Zoom(ZOOMS[index.min(ZOOMS.len() - 1)]));
            }
            Pref::UnderlineLinks(on) => {
                prefs.always_underline_links = Some(on);
                self.keep("always_underline_links", on);
                self.tell(Effect::Rows);
            }
            Pref::ShowReactions(on) => {
                prefs.show_reactions = Some(on);
                self.keep("show_reactions", on);
                self.tell(Effect::Rows);
            }
            Pref::ReducedMotion(on) => {
                let animate = if on { Animate::Never } else { Animate::Focused };
                prefs.animate = animate;
                self.keep("animate", animate);
            }
            Pref::LinkPreviews(on) => {
                prefs.link_previews = Some(on);
                self.keep("link_previews", on);
                self.tell(Effect::Rows);
            }
            Pref::CollapseLong(on) => {
                self.layout.collapse_long = on;
                self.keep("collapse_long", on);
                self.tell(Effect::Rows);
            }
            Pref::Display(edit) => self.client.dispatch(Action::Display(edit)),
            Pref::ShowIdle(on) => {
                prefs.show_idle = Some(on);
                self.keep("show_idle", on);
                self.tell(Effect::Idle);
            }
            other => return Some(other),
        }
        None
    }
}
