use crate::*;

pub fn plain(text: &str) -> Body {
    let runs = inline(&links::escape_linked(text));
    Body {
        jumbo: false,
        parts: vec![Part {
            shape: Shape::Text,
            quoted: false,
            quote_start: false,
            quote_end: false,
            margin: 0.0,
            padding: 0.0,
            runs,
        }],
    }
}

pub fn plain_mentioned(text: &str, mentions: &[Mentioned], link_color: u32) -> Body {
    let mut found: Vec<(usize, &Mentioned)> = mentions
        .iter()
        .filter(|mention| !mention.text.is_empty())
        .flat_map(|mention| mention.at.iter().map(move |&at| (at, mention)))
        .filter(|(at, mention)| {
            text.get(*at..)
                .is_some_and(|rest| rest.starts_with(&mention.text))
        })
        .collect();
    if found.is_empty() {
        return plain(text);
    }
    found.sort_by_key(|(at, _)| *at);
    let typed = |words: &str| {
        let core = words.trim();
        let lead = &words[..words.len() - words.trim_start().len()];
        let trail = &words[words.trim_end().len()..];
        let spaces = |kept: &str| {
            (!kept.is_empty()).then(|| Run {
                text: kept.to_owned(),
                ..Run::default()
            })
        };
        let mut runs: Vec<Run> = spaces(lead).into_iter().collect();
        if !core.is_empty() {
            runs.extend(inline(&links::escape_linked(core)));
        }
        runs.extend(spaces(if core.is_empty() { "" } else { trail }));
        runs
    };
    let mut runs = Vec::new();
    let mut last = 0;
    for (at, mention) in found {
        if at < last {
            continue;
        }
        runs.extend(typed(&text[last..at]));
        runs.push(Run {
            text: mention.text.clone(),
            link: Some(mention::link(&mention.target)),
            color: Some(mention.color.unwrap_or(link_color) & 0xff_ffff),
            ..Run::default()
        });
        last = at + mention.text.len();
    }
    runs.extend(typed(&text[last..]));
    Body {
        jumbo: false,
        parts: vec![Part {
            shape: Shape::Text,
            quoted: false,
            quote_start: false,
            quote_end: false,
            margin: 0.0,
            padding: 0.0,
            runs,
        }],
    }
}
