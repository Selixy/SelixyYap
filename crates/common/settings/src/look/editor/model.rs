use selixyyap_core::theme;

pub struct Editor {
    pub editing: Option<String>,
    pub base: &'static str,
    pub theme: theme::Theme,
    pub name: String,
    pub fields: Vec<(String, String, bool)>,
    pub start: usize,
    pub confirming: bool,
}

impl Editor {
    pub fn new(
        editing: Option<String>,
        base: &'static str,
        theme: theme::Theme,
        name: String,
    ) -> Self {
        let mut editor = Self {
            editing,
            base,
            theme,
            name,
            fields: Vec::new(),
            start: 0,
            confirming: false,
        };
        editor.fill();
        editor
    }

    pub fn fill(&mut self) {
        self.fields = theme::Theme::NAMES
            .iter()
            .enumerate()
            .filter_map(|(index, name)| {
                Some((
                    theme::token(name),
                    theme::hex(self.theme.colour(index)?),
                    false,
                ))
            })
            .collect();
    }

    pub fn edit(&mut self, index: usize, text: String) -> bool {
        let parsed = theme::parse(&text);
        let Some(field) = self.fields.get_mut(index) else {
            return false;
        };
        (field.1, field.2) = (text, parsed.is_none());
        match (parsed, self.theme.colour_mut(index)) {
            (Some(colour), Some(slot)) if *slot != colour => {
                *slot = colour;
                true
            }
            _ => false,
        }
    }

    pub fn valid(&self) -> bool {
        self.fields.iter().all(|(_, _, wrong)| !wrong)
    }
}
