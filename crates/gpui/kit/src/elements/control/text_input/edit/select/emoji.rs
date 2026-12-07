// Un émoji personnalisé écrit `<:nom:id>` se montre en une image : le curseur le passe d'un pas.

use selixyyap_gpui_constants::find_emojis;

use super::boundaries::{next_grapheme, previous_grapheme};

pub(super) fn step_left(text: &str, from: usize) -> usize {
    find_emojis(text, &[])
        .into_iter()
        .find(|emoji| emoji.range.start < from && from <= emoji.range.end)
        .map_or_else(|| previous_grapheme(text, from), |emoji| emoji.range.start)
}

pub(super) fn step_right(text: &str, from: usize) -> usize {
    find_emojis(text, &[])
        .into_iter()
        .find(|emoji| emoji.range.start <= from && from < emoji.range.end)
        .map_or_else(|| next_grapheme(text, from), |emoji| emoji.range.end)
}

#[cfg(test)]
mod tests {
    use super::{step_left, step_right};

    #[test]
    fn a_custom_emoji_is_one_step() {
        let text = "a<:pog:5>b";
        assert_eq!(step_right(text, 1), 9);
        assert_eq!(step_left(text, 9), 1);
        assert_eq!(step_right(text, 0), 1);
        assert_eq!(step_left(text, 10), 9);
    }
}
