use selixyyap_core::{chat::ChatMessage, clock};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Clock {
    pub twelve_hour: bool,
    pub seconds: bool,
}

impl Clock {
    pub fn sent(self, message: &ChatMessage, now: u64) -> String {
        if message.timestamp == 0 {
            return message.time.clone();
        }
        clock::sent(message.timestamp, now, self.twelve_hour, self.seconds)
    }
}
