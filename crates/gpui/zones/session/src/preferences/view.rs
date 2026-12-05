use selixyyap_layout::Clock;

use crate::session::Session;

impl Session {
    pub fn members_hidden(&self) -> bool {
        self.layout.members_hidden
    }

    pub fn profile_panel_hidden(&self) -> bool {
        self.layout.profile_panel_hidden
    }

    pub fn system_title_bar(&self) -> Option<bool> {
        self.layout.system_title_bar
    }

    pub fn clock(&self) -> Clock {
        self.layout.prefs.clock()
    }

    pub fn twelve_hour(&self) -> bool {
        self.clock().twelve_hour
    }
}
