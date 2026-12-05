use crate::*;

pub fn only_emoji(text: &str) -> bool {
    let mut count = 0;
    for word in text.split_whitespace() {
        let mut rest = word;
        while !rest.is_empty() {
            let end = emoji_at(rest);
            if end == 0 {
                return false;
            }
            rest = &rest[end..];
            count += 1;
        }
    }
    (1..=30).contains(&count)
}

pub fn ends_in_text(body: &Body, index: usize) -> bool {
    index + 1 == body.parts.len() && matches!(body.parts[index].shape, Shape::Text | Shape::Subtext)
}
