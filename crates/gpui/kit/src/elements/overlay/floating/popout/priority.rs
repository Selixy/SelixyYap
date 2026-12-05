use super::Popout;

impl Popout {
    pub fn priority(mut self, priority: usize) -> Self {
        self.priority = priority;
        self
    }
}
