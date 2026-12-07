use super::TextPreview;

pub const COLLAPSED_LINES: usize = 6;
pub const EXPANDED_LINES: usize = 100;

#[derive(Debug, PartialEq, Eq)]
pub struct Excerpt<'a> {
    pub text: &'a str,
    pub lines: usize,
    pub hidden_lines: Option<usize>,
    pub bytes_left: Option<u64>,
    pub foldable: bool,
}

impl TextPreview {
    pub fn excerpt(&self, expanded: bool) -> Excerpt<'_> {
        let limit = if expanded {
            EXPANDED_LINES
        } else {
            COLLAPSED_LINES
        };
        let lines = self.content.split('\n').count();
        let end = self
            .content
            .match_indices('\n')
            .nth(limit - 1)
            .map_or(self.content.len(), |(at, _)| at);
        let whole = self.left == 0;
        Excerpt {
            text: &self.content[..end],
            lines,
            hidden_lines: (whole && expanded && lines > limit).then(|| lines - limit),
            bytes_left: (!whole).then_some(self.left),
            foldable: expanded || limit < lines,
        }
    }
}

pub fn markdown_blocks(source: &str) -> Vec<&str> {
    let mut blocks = Vec::new();
    let (mut start, mut end, mut fenced) = (None, 0, false);
    let (mut at, mut previous) = (0, "");
    for line in source.split_inclusive('\n') {
        let words = line.trim();
        if words.is_empty() && !fenced {
            if let Some(from) = start.take() {
                blocks.push(&source[from..end]);
            }
        } else {
            if !fenced
                && interrupts(previous, line)
                && let Some(from) = start.take()
            {
                blocks.push(&source[from..end]);
            }
            start.get_or_insert(at);
            end = at + line.trim_end_matches('\n').len();
            fenced ^= words.starts_with("```");
        }
        at += line.len();
        previous = line;
    }
    if let Some(from) = start {
        blocks.push(&source[from..end]);
    }
    blocks
}

fn interrupts(previous: &str, line: &str) -> bool {
    let listed = |line: &str| {
        let words = line.trim_start();
        let numbered = words.trim_start_matches(|digit: char| digit.is_ascii_digit());
        let bulleted = ["- ", "* ", "+ "]
            .iter()
            .any(|mark| words.starts_with(mark));
        bulleted || (numbered.len() < words.len() && numbered.starts_with(". "))
    };
    let heading =
        |line: &str| line.trim_start_matches('#').starts_with(' ') && line.starts_with('#');
    let continued = previous.starts_with(char::is_whitespace) || listed(previous);
    heading(line) || heading(previous) || (listed(line) && !continued)
}
