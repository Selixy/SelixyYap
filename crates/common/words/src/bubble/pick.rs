use super::Bubble;

impl Bubble {
    pub fn take(&mut self, text: &str) -> Option<(std::ops::Range<usize>, String)> {
        if self.text != text {
            return None;
        }
        let chosen = self.words.get(self.lit())?.clone();
        let range = self.range.clone();
        let rest = text.get(range.end..)?;
        self.dismissed = Some((range.start, chosen.clone()));
        self.words.clear();
        let spaced = rest.starts_with(' ');
        let inserted = if spaced { chosen } else { format!("{chosen} ") };
        Some((range, inserted))
    }

    pub fn dismiss(&mut self, text: &str) {
        let typed = text.get(self.range.clone()).unwrap_or("").to_owned();
        self.dismissed = Some((self.range.start, typed));
        self.words.clear();
    }

    pub fn clear(&mut self) {
        self.words.clear();
        self.dismissed = None;
    }
}
