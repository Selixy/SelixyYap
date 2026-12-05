use selixyyap_gpui_screens_common as shared;

use crate::root::ServerSettings;

pub(crate) type Ui<'a> = shared::Ui<'a, ServerSettings>;
pub(crate) type Handle = shared::Handle<ServerSettings>;

impl shared::MenuHost for ServerSettings {
    fn open_menu(&mut self, menu: shared::Dropdown) {
        self.local.menu = Some(menu);
    }

    fn close_menu(&mut self) {
        self.local.menu = None;
    }
}
