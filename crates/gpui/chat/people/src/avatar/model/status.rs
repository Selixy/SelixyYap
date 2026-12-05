use selixyyap_core::chat::Presence;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Online,
    Idle,
    Busy,
    Offline,
}

impl From<Status> for Presence {
    fn from(status: Status) -> Self {
        match status {
            Status::Online => Self::Online,
            Status::Idle => Self::Idle,
            Status::Busy => Self::DoNotDisturb,
            Status::Offline => Self::Offline,
        }
    }
}

impl From<Presence> for Status {
    fn from(presence: Presence) -> Self {
        match presence {
            Presence::Online | Presence::Mobile => Self::Online,
            Presence::Idle => Self::Idle,
            Presence::DoNotDisturb => Self::Busy,
            Presence::Offline => Self::Offline,
        }
    }
}
