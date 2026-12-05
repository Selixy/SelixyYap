use selixyyap_core::voice::Participant;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Focus {
    Person(String),
    Stream(String),
    OwnScreen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pip {
    None,
    Watched,
    Shared,
    Camera(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    OwnScreen,
    Stream(usize),
    Person(usize),
}

#[derive(Clone, Copy)]
pub struct Stage<'a> {
    pub participants: &'a [Participant],
    pub sharing: bool,
}
