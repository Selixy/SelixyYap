// Finds the Markdown a message field shows while it is typed, with its place in the source.
use std::ops::Range;

const FENCES: [&str; 6] = ["**", "__", "~~", "||", "*", "_"];

#[derive(Debug, PartialEq)]
pub(super) struct Marked {
    pub(super) fence: &'static str,
    pub(super) whole: Range<usize>,
}

fn code(rest: &str) -> Option<(&'static str, usize)> {
    let fence = if rest.starts_with("```") { "```" } else { "`" };
    let inner = rest.strip_prefix(fence)?;
    let close = inner.find(fence).filter(|&close| close > 0)?;
    Some((fence, close + fence.len() * 2))
}

fn paired(text: &str, at: usize) -> Option<(&'static str, usize)> {
    let rest = &text[at..];
    let fence = FENCES.into_iter().find(|fence| rest.starts_with(fence))?;
    let word = |side: Option<char>| side.is_some_and(char::is_alphanumeric);
    if fence == "_" && word(text[..at].chars().next_back()) {
        return None;
    }
    let inner = &rest[fence.len()..];
    let mut closes = inner.match_indices(fence).map(|(close, _)| close);
    let close = closes.find(|&close| {
        let after = inner[close + fence.len()..].chars().next();
        close > 0 && after != fence.chars().next() && !(fence == "_" && word(after))
    })?;
    let spaced = fence == "*" && inner.starts_with(char::is_whitespace);
    (!spaced).then_some((fence, close + fence.len() * 2))
}

pub(super) fn scan(text: &str) -> Vec<Marked> {
    let mut found = Vec::new();
    if !text.contains(['*', '_', '~', '|', '`']) {
        return found;
    }
    let mut at = 0;
    while let Some(next) = text[at..].chars().next() {
        if next == '\\' {
            let escaped = text[at + 1..].chars().next().map_or(0, char::len_utf8);
            at += 1 + escaped;
        } else if let Some((fence, length)) = code(&text[at..]) {
            let whole = at..at + length;
            found.push(Marked { fence, whole });
            at += length;
        } else if let Some((fence, length)) = paired(text, at) {
            let whole = at..at + length;
            found.push(Marked { fence, whole });
            at += fence.len();
        } else {
            let doubled = FENCES.into_iter().find(|f| text[at..].starts_with(f));
            at += doubled.map_or(next.len_utf8(), str::len);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::scan;

    #[test]
    fn finds_each_fence_once_with_its_place() {
        let found = scan("||test|| **test** *test* `a*b*` snake_case_name \\*no*");
        let found: Vec<_> = found.iter().map(|m| (m.fence, m.whole.clone())).collect();
        assert_eq!(
            found,
            [("||", 0..8), ("**", 9..17), ("*", 18..24), ("`", 25..31)]
        );
    }
}
