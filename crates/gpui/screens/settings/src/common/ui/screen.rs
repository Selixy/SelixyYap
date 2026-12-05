use selixyyap_gpui_screens_common as shared;

use crate::root::Settings;

pub(crate) type Ui<'a> = shared::Ui<'a, Settings>;
pub(crate) type Handle = shared::Handle<Settings>;

impl shared::MenuHost for Settings {
    fn open_menu(&mut self, menu: shared::Dropdown) {
        self.menu = Some(menu);
    }

    fn close_menu(&mut self) {
        self.menu = None;
    }
}
