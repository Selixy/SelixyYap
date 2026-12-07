use crate::privacy::Privacy;

pub(crate) const GUILDS: u64 = 20;
pub(crate) const COMMANDS: u64 = 23;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgeGate {
    Commands,
    Guilds,
}

impl AgeGate {
    pub(crate) fn field(self) -> u64 {
        match self {
            Self::Commands => COMMANDS,
            Self::Guilds => GUILDS,
        }
    }
}

impl Privacy {
    pub fn age_gate_open(&self, gate: AgeGate) -> bool {
        self.text_flag(gate.field(), false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::privacy::{Change, write};

    #[test]
    fn an_age_gate_is_closed_until_it_is_opened_on_its_own_field() {
        let mut privacy = Privacy::default();
        assert!(!privacy.age_gate_open(AgeGate::Commands));
        privacy.update(&write("", &Change::AgeGate(AgeGate::Commands, true)));
        assert!(privacy.age_gate_open(AgeGate::Commands));
        assert!(!privacy.age_gate_open(AgeGate::Guilds));
    }
}
