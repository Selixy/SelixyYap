use selixyyap_layout::Themes;

use crate::{Desk, Effect};

impl Desk<'_> {
    pub fn choose_theme(&mut self, themes: &mut Themes, id: &str) {
        let Some(id) = themes.lookup(id).map(|(id, _)| id.to_owned()) else {
            return;
        };
        if self.writes {
            themes.choose(self.client.root(), &id);
        } else {
            themes.chosen = Some(id);
        }
        self.tell(Effect::Theme);
    }

}
