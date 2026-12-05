use std::ops::Range;

pub(super) fn offset_from_utf16(text: &str, offset: usize) -> usize {
    let mut counted = 0;
    for (index, character) in text.char_indices() {
        if counted >= offset {
            return index;
        }
        counted += character.len_utf16();
    }
    text.len()
}

fn offset_to_utf16(text: &str, offset: usize) -> usize {
    text[..text.floor_char_boundary(offset)]
        .encode_utf16()
        .count()
}

pub(super) fn range_from_utf16(text: &str, range: &Range<usize>) -> Range<usize> {
    offset_from_utf16(text, range.start)..offset_from_utf16(text, range.end)
}

pub(super) fn range_to_utf16(text: &str, range: &Range<usize>) -> Range<usize> {
    offset_to_utf16(text, range.start)..offset_to_utf16(text, range.end)
}
