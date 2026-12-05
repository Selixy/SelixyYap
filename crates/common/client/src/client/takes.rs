use crate::client::*;

impl Client {
    pub fn take_linking(&mut self) -> Option<UnboundedReceiver<Progress>> {
        self.link_progress.take()
    }

    pub fn take_signing(&mut self) -> Option<UnboundedReceiver<Progress>> {
        self.sign_progress.take()
    }

    pub fn take_sounds(&mut self) -> Vec<selixyyap_core::sounds::Sound> {
        std::mem::take(&mut self.sounds)
    }

    pub fn take_alerts(&mut self) -> Vec<selixyyap_core::chat::Alert> {
        std::mem::take(&mut self.alerts)
    }

    pub fn take_copied_picture(&mut self) -> Option<Vec<u8>> {
        self.copied_picture.take()
    }

    pub fn link_stopped(&mut self) -> bool {
        std::mem::take(&mut self.link_stopped)
    }
}
