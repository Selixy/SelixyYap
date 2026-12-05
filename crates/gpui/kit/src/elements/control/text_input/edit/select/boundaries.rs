use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

pub(super) fn previous_grapheme(text: &str, from: usize) -> usize {
    text.grapheme_indices(true)
        .rev()
        .find_map(|(index, _)| (index < from).then_some(index))
        .unwrap_or(0)
}

pub(super) fn next_grapheme(text: &str, from: usize) -> usize {
    text.grapheme_indices(true)
        .find_map(|(index, _)| (index > from).then_some(index))
        .unwrap_or(text.len())
}

pub(super) fn previous_word(text: &str, from: usize) -> usize {
    text.unicode_word_indices()
        .rev()
        .find_map(|(index, _)| (index < from).then_some(index))
        .unwrap_or(0)
}

pub(super) fn next_word(text: &str, from: usize) -> usize {
    text.unicode_word_indices()
        .map(|(index, word)| index + word.len())
        .find(|end| *end > from)
        .unwrap_or(text.len())
}

pub(crate) fn word_around(text: &str, at: usize) -> Range<usize> {
    text.split_word_bound_indices()
        .map(|(index, word)| index..index + word.len())
        .find(|range| range.end > at)
        .unwrap_or(text.len()..text.len())
}
