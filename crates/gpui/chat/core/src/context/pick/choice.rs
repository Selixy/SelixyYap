#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PollPick {
    pub selected: Vec<u64>,
    pub results: bool,
    pub sent: bool,
}

impl PollPick {
    pub fn tap(&mut self, answer: u64, multiselect: bool) {
        if let Some(at) = self.selected.iter().position(|found| *found == answer) {
            self.selected.remove(at);
            return;
        }
        if !multiselect {
            self.selected.clear();
        }
        self.selected.push(answer);
    }

    pub fn toggle_results(&mut self) {
        self.results = !self.results;
        self.selected.clear();
    }
}
