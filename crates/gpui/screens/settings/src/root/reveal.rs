// Which private account values the account page shows in full.

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reveal {
    Email,
    Phone,
}

#[derive(Default)]
pub(crate) struct Revealed {
    email: bool,
    phone: bool,
}

impl Revealed {
    pub(crate) fn shows(&self, part: Reveal) -> bool {
        match part {
            Reveal::Email => self.email,
            Reveal::Phone => self.phone,
        }
    }

    pub(crate) fn toggle(&mut self, part: Reveal) {
        match part {
            Reveal::Email => self.email = !self.email,
            Reveal::Phone => self.phone = !self.phone,
        }
    }
}
