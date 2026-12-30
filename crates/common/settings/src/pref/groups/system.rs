use selixyyap_core::{application::Action, selixyyap_discord::display_settings::Edit};

use crate::{Desk, Effect, Pref};

impl Desk<'_> {
    pub(in crate::pref) fn system(&mut self, pref: Pref) -> Option<Pref> {
        let prefs = &mut self.layout.prefs;
        match pref {
            Pref::HourCycle(index) => {
                let code = index.min(2) as u8;
                prefs.set_hour_cycle(code);
                prefs.apply_clock();
                self.keep("hour_cycle", code);
                self.keep("twelve_hour_clock", self.layout.prefs.twelve_hour_clock);
                self.tell(Effect::Clock);
                self.client.dispatch(Action::Display(Edit::HourCycle(code)));
            }
            Pref::Seconds(on) => {
                prefs.clock_seconds = on;
                self.keep("clock_seconds", on);
                self.tell(Effect::Clock);
            }
            Pref::DateFormat(index) => {
                prefs.date_format = Some(index as i32);
                prefs.apply_clock();
                self.keep("date_format", index);
                self.tell(Effect::Clock);
            }
            Pref::GpuRendering(on) => {
                prefs.gpu_rendering = on;
                self.keep("gpu_rendering", on);
            }
            Pref::GpuEncoding(on) => {
                self.layout.voice.gpu_encoding = Some(on);
                selixyyap_core::stream_worker::set_hardware_encoding(on);
                self.keep("gpu_encoding", on);
            }
            Pref::CloseToTray(on) => {
                prefs.close_to_tray = Some(on);
                self.keep("close_to_tray", on);
            }
            Pref::MultipleWindows(on) => {
                prefs.multiple_windows = on;
                self.keep("multiple_windows", on);
            }
            Pref::DeveloperMode(on) => {
                self.layout.developer_mode = on;
                self.keep("developer_mode", on);
                self.client.dispatch(Action::DeveloperMode(on));
            }
            Pref::CheckUpdates(on) => {
                prefs.check_for_updates = Some(on);
                self.keep("check_for_updates", on);
                if on {
                    self.tell(Effect::LookForUpdates);
                }
            }
            Pref::Nightlies(on) => {
                prefs.update_nightlies = on;
                self.keep("update_nightlies", on);
            }
            Pref::SystemTitleBar(on) => {
                self.layout.system_title_bar = Some(on);
                self.keep("system_title_bar", on);
                self.tell(Effect::TitleBar(on));
            }
            other => return Some(other),
        }
        None
    }
}
