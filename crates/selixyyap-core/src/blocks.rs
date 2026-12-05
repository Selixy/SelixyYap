use std::borrow::Cow;
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    Heading(u8),
    Subtext,
    Code,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub kind: Kind,
    pub quoted: bool,
    pub runs: Vec<Range<usize>>,
}

impl Block {
    pub fn text<'a>(&self, markdown: &'a str) -> Cow<'a, str> {
        match self.runs.as_slice() {
            [] => "".into(),
            [run] => markdown[run.clone()].into(),
            runs => runs
                .iter()
                .map(|run| &markdown[run.clone()])
                .collect::<Vec<_>>()
                .join("\n")
                .into(),
        }
    }

    pub fn offset(&self, at: usize, len: usize) -> Option<usize> {
        let mut start = 0;
        for run in &self.runs {
            if run.start <= at && at + len <= run.end {
                return Some(start + at - run.start);
            }
            start += run.len() + 1;
        }
        None
    }
}

pub fn split(markdown: &str) -> Option<Vec<Block>> {
    let maybe = markdown.contains("```")
        || markdown.split('\n').any(|line| {
            let line = line.trim_start_matches(' ');
            line.starts_with('#') || line.starts_with("-#") || line.starts_with('>')
        });
    if !maybe {
        return None;
    }
    let mut blocks = Vec::new();
    for part in scan(markdown, true) {
        match part {
            Part::Block(kind, range) => blocks.push(Block {
                kind,
                quoted: false,
                runs: vec![range],
            }),
            Part::Quote(lines) => quote(markdown, &lines, &mut blocks),
        }
    }
    match blocks.as_slice() {
        [] => None,
        [only] if only.kind == Kind::Text && !only.quoted => None,
        _ => Some(blocks),
    }
}

fn quote(markdown: &str, lines: &[Range<usize>], blocks: &mut Vec<Block>) {
    let mut text = String::new();
    let mut starts = Vec::with_capacity(lines.len());
    for line in lines {
        if !starts.is_empty() {
            text.push('\n');
        }
        starts.push(text.len());
        text.push_str(&markdown[line.clone()]);
    }
    let first = blocks.len();
    for part in scan(&text, false) {
        if let Part::Block(kind, range) = part {
            let runs = lines
                .iter()
                .zip(&starts)
                .filter_map(|(line, &start)| {
                    let end = start + line.len();
                    let from = range.start.max(start);
                    let to = range.end.min(end);
                    let inside = from < to || (line.is_empty() && range.contains(&start));
                    inside.then(|| line.start + from - start..line.start + to - start)
                })
                .collect();
            blocks.push(Block {
                kind,
                quoted: true,
                runs,
            });
        }
    }
    if blocks.len() == first {
        blocks.push(Block {
            kind: Kind::Text,
            quoted: true,
            runs: Vec::new(),
        });
    }
}

enum Part {
    Block(Kind, Range<usize>),
    Quote(Vec<Range<usize>>),
}

fn scan(text: &str, quotes: bool) -> Vec<Part> {
    let bytes = text.as_bytes();
    let spoilers = crate::spoiler::spans(text);
    let mut spoilers = spoilers.iter().peekable();
    let mut parts = Vec::new();
    let mut start = 0;
    let mut at = 0;
    let mut line_start = true;
    let mut fresh = true;
    let flush = |parts: &mut Vec<Part>, start: usize, end: usize| {
        if start < end {
            let end = if bytes[end - 1] == b'\n' {
                end - 1
            } else {
                end
            };
            parts.push(Part::Block(Kind::Text, start..end));
        }
    };
    while at < text.len() {
        while spoilers.next_if(|spoiler| spoiler.end <= at).is_some() {}
        if let Some(spoiler) = spoilers.peek()
            && spoiler.start <= at
        {
            at = spoiler.end;
            line_start = false;
            fresh = false;
            continue;
        }
        if line_start {
            let found = if quotes { quoted(text, at) } else { None };
            if let Some((lines, end)) = found {
                flush(&mut parts, start, at);
                parts.push(Part::Quote(lines));
                (start, at, fresh) = (end, end, true);
                continue;
            }
            if let Some((kind, content, end)) = heading(text, at, fresh) {
                flush(&mut parts, start, at);
                parts.push(Part::Block(kind, content));
                (start, at, fresh) = (end, end, true);
                continue;
            }
        }
        match bytes[at] {
            b'\n' => {
                at += 1;
                line_start = true;
                fresh = false;
                continue;
            }
            b'\\' => {
                at += 1;
                if let Some(next) = text[at..].chars().next()
                    && !next.is_alphanumeric()
                    && !next.is_whitespace()
                {
                    at += next.len_utf8();
                }
            }
            b'`' => {
                if let Some((content, end)) = code(text, at) {
                    flush(&mut parts, start, at);
                    parts.push(Part::Block(Kind::Code, content));
                    at = if bytes.get(end) == Some(&b'\n') {
                        end + 1
                    } else {
                        end
                    };
                    line_start = at > end;
                    (start, fresh) = (at, false);
                    continue;
                }
                at = inline_code(text, at);
            }
            _ => at += text[at..].chars().next().map_or(1, char::len_utf8),
        }
        line_start = false;
        fresh = false;
    }
    flush(&mut parts, start, text.len());
    parts
}

fn heading(text: &str, at: usize, fresh: bool) -> Option<(Kind, Range<usize>, usize)> {
    let line_end = text[at..].find('\n').map_or(text.len(), |end| at + end);
    let next = (line_end + 1).min(text.len());
    let line = &text[at..line_end];
    let marked = if fresh {
        line.trim_start_matches(' ')
    } else {
        line
    };
    let marker_at = at + line.len() - marked.len();
    let content = |content: &str| {
        let start = content.as_ptr() as usize - text.as_ptr() as usize;
        start..start + content.len()
    };
    if let Some(after) = marked.strip_prefix("-#") {
        let rest = after.trim_start_matches(' ');
        if rest.len() == after.len() || rest.starts_with("-#") || rest.trim().is_empty() {
            return None;
        }
        return Some((Kind::Subtext, content(rest.trim()), next));
    }
    let level = marked.bytes().take_while(|&byte| byte == b'#').count();
    if !(1..=3).contains(&level) {
        return None;
    }
    let after = &text[marker_at + level..line_end];
    let rest = after.trim_start();
    if rest.len() == after.len() || rest.trim().is_empty() {
        return None;
    }
    let hashes = rest.bytes().take_while(|&byte| byte == b'#').count();
    if (1..=3).contains(&hashes) && rest[hashes..].starts_with(char::is_whitespace) {
        return None;
    }
    let rest = rest.trim_end();
    let stripped = rest.trim_end_matches('#');
    let shown = if stripped.trim().is_empty() {
        &rest[..1]
    } else {
        stripped.trim_end()
    };
    Some((Kind::Heading(level as u8), content(shown), next))
}

fn quoted(text: &str, at: usize) -> Option<(Vec<Range<usize>>, usize)> {
    let marker = |at: usize| -> Option<(usize, bool)> {
        let line = &text[at..];
        let marked = line.trim_start_matches(' ');
        let after = at + line.len() - marked.len();
        if let Some(rest) = marked.strip_prefix(">>>") {
            return rest.starts_with(' ').then_some((after + 4, true));
        }
        let rest = marked.strip_prefix('>')?;
        (!rest.starts_with(">>") && rest.starts_with(' ')).then_some((after + 2, false))
    };
    let (content, all) = marker(at)?;
    let mut lines = Vec::new();
    if all {
        lines.push(content..text.len());
        return Some((lines, text.len()));
    }
    let mut content = content;
    loop {
        let end = text[content..]
            .find('\n')
            .map_or(text.len(), |end| content + end);
        lines.push(content..end);
        let next = (end + 1).min(text.len());
        match marker(next) {
            Some((after, false)) if end < text.len() => content = after,
            _ => return Some((lines, next)),
        }
    }
}

fn code(text: &str, at: usize) -> Option<(Range<usize>, usize)> {
    let open = at + 3;
    if !text[at..].starts_with("```") {
        return None;
    }
    let language = text[open..]
        .bytes()
        .take_while(|&byte| byte.is_ascii_alphanumeric() || b"_+-.#".contains(&byte))
        .count();
    let with_language = (language > 0 && text.as_bytes().get(open + language) == Some(&b'\n'))
        .then_some(open + language + 1);
    with_language
        .into_iter()
        .chain([open])
        .find_map(|start| fenced(text, start))
}

fn fenced(text: &str, start: usize) -> Option<(Range<usize>, usize)> {
    let start = start + text[start..].len() - text[start..].trim_start_matches('\n').len();
    let first = text[start..].chars().next()?;
    let close = start + first.len_utf8() + text[start + first.len_utf8()..].find("```")?;
    let end = start + text[start..close].trim_end_matches('\n').len();
    Some((start..end, close + 3))
}

fn inline_code(text: &str, at: usize) -> usize {
    let run = text[at..].bytes().take_while(|&byte| byte == b'`').count();
    let after = at + run;
    let Some(first) = text[after..].chars().next() else {
        return after;
    };
    let from = after + first.len_utf8();
    match crate::spoiler::find_run(&text[from..], &text[at..after]) {
        Some(end) => from + end + run,
        None => after,
    }
}

#[cfg(test)]
mod tests;
