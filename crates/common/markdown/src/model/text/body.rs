use crate::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Body {
    pub parts: Vec<Part>,
    pub jumbo: bool,
}

impl Body {
    pub fn plain(&self) -> String {
        self.parts
            .iter()
            .map(Part::plain)
            .collect::<Vec<_>>()
            .join("\n")
    }
}
