use super::{DEFAULTS, desktop};

pub(super) fn names_selixyyap(line: &str) -> bool {
    line.split_once('=')
        .and_then(|(_, value)| value.split(';').next())
        .is_some_and(|first| first.trim() == desktop())
}

pub(super) fn key(line: &str) -> Option<&str> {
    line.split_once('=').map(|(key, _)| key.trim())
}

fn defaults(lines: &[&str]) -> Option<(usize, usize)> {
    let start = lines.iter().position(|line| line.trim() == DEFAULTS)? + 1;
    let end = lines[start..]
        .iter()
        .position(|line| line.trim_start().starts_with('['))
        .map_or(lines.len(), |next| start + next);
    Some((start, end))
}

pub(super) fn default_line<'a>(text: &'a str, scheme: &str) -> Option<&'a str> {
    let lines: Vec<&str> = text.lines().collect();
    let (start, end) = defaults(&lines)?;
    lines[start..end]
        .iter()
        .find(|line| key(line) == Some(scheme))
        .copied()
}

pub(super) fn with_line(text: &str, scheme: &str, line: Option<&str>) -> String {
    let mut lines: Vec<&str> = text.lines().collect();
    match defaults(&lines) {
        None => {
            if let Some(line) = line {
                if !lines.is_empty() {
                    lines.push("");
                }
                lines.extend([DEFAULTS, line]);
            }
        }
        Some((start, end)) => {
            let index = lines[start..end]
                .iter()
                .position(|line| key(line) == Some(scheme))
                .map(|index| start + index);
            match (index, line) {
                (Some(index), Some(line)) => lines[index] = line,
                (Some(index), None) => {
                    lines.remove(index);
                }
                (None, Some(line)) => {
                    let after = lines[start..end]
                        .iter()
                        .rposition(|line| !line.trim().is_empty())
                        .map_or(start, |last| start + last + 1);
                    lines.insert(after, line);
                }
                (None, None) => {}
            }
        }
    }
    let mut text = lines.join("\n");
    if !text.is_empty() {
        text.push('\n');
    }
    text
}
