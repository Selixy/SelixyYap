// Splits a text into the words worth checking, leaving links, mentions and code alone.
use std::ops::Range;

pub(crate) struct Word<'a> {
    pub(crate) range: Range<usize>,
    pub(crate) text: &'a str,
}

const JOINERS: [char; 3] = ['\'', '\u{2019}', '-'];

fn code_spans(text: &str) -> Vec<Range<usize>> {
    let mut spans = Vec::new();
    let mut open = None;
    for (at, c) in text.char_indices() {
        if c != '`' {
            continue;
        }
        match open.take() {
            Some(start) => spans.push(start..at),
            None => open = Some(at),
        }
    }
    if let Some(start) = open {
        spans.push(start..text.len());
    }
    spans
}

fn is_markup(chunk: &str) -> bool {
    let trimmed = chunk.trim_matches(|c: char| !c.is_alphanumeric() && c != ':' && c != '<');
    chunk.contains("://")
        || trimmed.starts_with("www.")
        || chunk.contains(['@', '<', '>', '_', '\\', '/', '#'])
        || (trimmed.len() > 2 && trimmed.starts_with(':') && trimmed.ends_with(':'))
}

fn tokens(chunk: &str, base: usize, out: &mut Vec<Range<usize>>) {
    let mut start = None;
    let mut last_letter = 0;
    let chars: Vec<(usize, char)> = chunk.char_indices().collect();
    for (index, &(at, c)) in chars.iter().enumerate() {
        let joins = JOINERS.contains(&c)
            && start.is_some()
            && chars
                .get(index + 1)
                .is_some_and(|&(_, next)| next.is_alphabetic());
        if c.is_alphabetic() || joins {
            start.get_or_insert(at);
            if c.is_alphabetic() {
                last_letter = at + c.len_utf8();
            }
        } else if let Some(from) = start.take() {
            out.push(base + from..base + last_letter);
        }
    }
    if let Some(from) = start {
        out.push(base + from..base + last_letter);
    }
}

fn touches_digit(text: &str, range: &Range<usize>) -> bool {
    text[..range.start]
        .chars()
        .next_back()
        .is_some_and(|c| c.is_ascii_digit())
        || text[range.end..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit())
}

pub(crate) fn find(text: &str) -> Vec<Word<'_>> {
    let code = code_spans(text);
    let mut ranges = Vec::new();
    let mut start = None;
    for (at, c) in text.char_indices().chain([(text.len(), ' ')]) {
        match (c.is_whitespace(), start) {
            (false, None) => start = Some(at),
            (true, Some(from)) => {
                start = None;
                let chunk = &text[from..at];
                if !is_markup(chunk) {
                    tokens(chunk, from, &mut ranges);
                }
            }
            _ => {}
        }
    }
    ranges
        .into_iter()
        .filter(|range| !code.iter().any(|span| span.contains(&range.start)))
        .filter(|range| !touches_digit(text, range))
        .map(|range| Word {
            text: &text[range.clone()],
            range,
        })
        .filter(|word| word.text.chars().count() > 1 && word.text.chars().any(char::is_lowercase))
        .collect()
}

