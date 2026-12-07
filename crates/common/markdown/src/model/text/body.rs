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

    pub fn copied(&self) -> String {
        let written = |run: &Run| match &run.emoji {
            Some((_, name)) => name.clone(),
            None => run.text.clone(),
        };
        self.parts
            .iter()
            .map(|part| part.runs.iter().map(written).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn is_blank(&self) -> bool {
        self.parts
            .iter()
            .flat_map(|part| &part.runs)
            .all(|run| run.emoji.is_none() && run.icon.is_none() && run.text.trim().is_empty())
    }
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn a_message_of_custom_emoji_alone_is_not_blank() {
        let emoji = [selixyyap_core::chat::CustomEmoji {
            text: ":pog:".into(),
            id: "42".into(),
            animated: false,
            usable: true,
            picture: "https://cdn.discordapp.com/emojis/42.png".into(),
        }];
        let mut body = parse(":pog:", &[], 0, "m", |_| false);
        with_emoji(&mut body, &emoji);
        assert!(body.jumbo);
        assert!(!body.is_blank());
        assert_eq!(body.copied(), ":pog:");
        assert!(parse("  ", &[], 0, "m", |_| false).is_blank());
    }
}
