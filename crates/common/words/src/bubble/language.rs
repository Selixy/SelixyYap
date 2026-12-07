use super::Bubble;

impl Bubble {
    pub fn language(&self, languages: &[String]) -> Option<&str> {
        self.language
            .as_deref()
            .filter(|chosen| languages.iter().any(|known| known == chosen))
    }

    pub fn ring(&mut self, languages: &[String], by: i32) {
        let now = self
            .language(languages)
            .and_then(|chosen| languages.iter().position(|known| known == chosen))
            .map_or(0, |at| at + 1);
        let count = languages.len() as i64 + 1;
        let next = (now as i64 + i64::from(by)).rem_euclid(count) as usize;
        self.language = next.checked_sub(1).map(|at| languages[at].clone());
    }
}
