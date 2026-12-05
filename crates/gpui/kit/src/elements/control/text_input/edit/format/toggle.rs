use std::ops::Range;

use super::mark::TextMark;

pub(super) struct Edited {
    pub text: String,
    pub selection: Range<usize>,
}

struct Layer {
    mark: TextMark,
    open: usize,
    close: usize,
}

fn layers(text: &str, selection: &Range<usize>) -> Vec<Layer> {
    let (mut start, mut end) = (selection.start, selection.end);
    let mut found = Vec::new();
    while let Some(mark) = TextMark::INLINE.into_iter().find(|mark| {
        let fence = mark.fence();
        text[..start].ends_with(fence) && text[end..].starts_with(fence)
    }) {
        let size = mark.fence().len();
        start -= size;
        found.push(Layer {
            mark,
            open: start,
            close: end,
        });
        end += size;
    }
    found
}

fn line_starts(text: &str, selection: &Range<usize>) -> Vec<usize> {
    let first = text[..selection.start].rfind('\n').map_or(0, |at| at + 1);
    let last = if selection.end > selection.start && text[..selection.end].ends_with('\n') {
        selection.end - 1
    } else {
        selection.end
    };
    let mut starts = vec![first];
    starts.extend(
        text[first..last]
            .match_indices('\n')
            .map(|(at, _)| first + at + 1),
    );
    starts
}

pub(super) fn is_on(text: &str, selection: &Range<usize>, mark: TextMark) -> bool {
    if mark == TextMark::Quote {
        let quote = mark.fence();
        return line_starts(text, selection)
            .iter()
            .all(|start| text[*start..].starts_with(quote));
    }
    layers(text, selection)
        .iter()
        .any(|layer| layer.mark == mark)
}

fn quoted(text: &str, selection: &Range<usize>) -> Edited {
    let quote = TextMark::Quote.fence();
    let starts = line_starts(text, selection);
    let removing = is_on(text, selection, TextMark::Quote);
    let mut out = text.to_owned();
    let (mut first, mut last) = (selection.start, selection.end);
    for (index, start) in starts.iter().enumerate().rev() {
        let shifted = *start;
        if removing {
            out.replace_range(shifted..shifted + quote.len(), "");
            last -= quote.len().min(last.saturating_sub(shifted));
            if index == 0 {
                first -= quote.len().min(first.saturating_sub(shifted));
            }
        } else if !text[*start..].starts_with(quote) {
            out.insert_str(shifted, quote);
            last += quote.len();
            if index == 0 {
                first += quote.len();
            }
        }
    }
    Edited {
        text: out,
        selection: first..last,
    }
}

pub(super) fn toggled(text: &str, selection: &Range<usize>, mark: TextMark) -> Edited {
    if mark == TextMark::Quote {
        return quoted(text, selection);
    }
    let fence = mark.fence();
    let size = fence.len();
    let mut out = text.to_owned();
    match layers(text, selection)
        .into_iter()
        .find(|layer| layer.mark == mark)
    {
        Some(layer) => {
            out.replace_range(layer.close..layer.close + size, "");
            out.replace_range(layer.open..layer.open + size, "");
            Edited {
                text: out,
                selection: selection.start - size..selection.end - size,
            }
        }
        None => {
            out.insert_str(selection.end, fence);
            out.insert_str(selection.start, fence);
            Edited {
                text: out,
                selection: selection.start + size..selection.end + size,
            }
        }
    }
}
