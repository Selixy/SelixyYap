use crate::privacy::Privacy;

pub(crate) const FRIENDS: u64 = 1;
pub(crate) const VOICE_CHANNEL: u64 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Joiner {
    Friends,
    VoiceChannel,
}

impl Joiner {
    pub(crate) fn field(self) -> u64 {
        match self {
            Self::Friends => FRIENDS,
            Self::VoiceChannel => VOICE_CHANNEL,
        }
    }
}

impl Privacy {
    pub fn party_allowed(&self, joiner: Joiner) -> bool {
        self.privacy_flag(joiner.field(), true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::privacy::Change;
    use crate::privacy::write;

    #[test]
    fn joining_is_allowed_until_it_is_turned_off_for_one_kind_of_joiner() {
        let mut privacy = Privacy::default();
        assert!(privacy.party_allowed(Joiner::Friends));
        privacy.update(&write("", &Change::PartyJoin(Joiner::Friends, false)));
        assert!(!privacy.party_allowed(Joiner::Friends));
        assert!(privacy.party_allowed(Joiner::VoiceChannel));
    }
}
