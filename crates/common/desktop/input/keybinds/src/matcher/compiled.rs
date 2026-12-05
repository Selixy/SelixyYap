use selixyyap_core::keybinds::Action;

pub(crate) struct Compiled {
    pub(super) action: Action,
    pub(super) keys: Vec<[usize; 2]>,
    pub(super) active: bool,
    pub(super) fresh: bool,
}

impl Compiled {
    pub(super) fn uses(&self, index: usize) -> bool {
        self.keys.iter().any(|key| key.contains(&index))
    }

    pub(super) fn satisfied(&self, held: &[bool]) -> bool {
        self.keys
            .iter()
            .all(|&[one, other]| held[one] || held[other])
    }

    pub(super) fn covers(&self, other: &Compiled) -> bool {
        self.keys.len() > other.keys.len() && other.keys.iter().all(|key| self.keys.contains(key))
    }
}
