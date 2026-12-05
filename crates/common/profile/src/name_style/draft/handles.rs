use crate::NameDraft;

impl NameDraft {
    pub fn bar(&self) -> bool {
        matches!(self.effect, 2 | 7)
    }

    pub fn handles(&self) -> &[String] {
        if self.effect == 2 {
            &self.ends
        } else {
            &self.prism
        }
    }

}
