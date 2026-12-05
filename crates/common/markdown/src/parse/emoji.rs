use crate::*;

pub fn with_emoji(body: &mut Body, emoji: &[selixyyap_core::chat::CustomEmoji]) {
    if emoji.is_empty() {
        return;
    }
    for part in &mut body.parts {
        if part.shape == Shape::Code {
            continue;
        }
        let mut runs = Vec::with_capacity(part.runs.len());
        for run in part.runs.drain(..) {
            if run.code || run.hidden {
                runs.push(run);
                continue;
            }
            let mut rest = run.text.as_str();
            while let Some((at, found)) = emoji
                .iter()
                .filter(|each| !each.text.is_empty())
                .filter_map(|each| rest.find(&each.text).map(|at| (at, each)))
                .min_by_key(|(at, _)| *at)
            {
                if at > 0 {
                    runs.push(Run {
                        text: rest[..at].to_owned(),
                        ..run.clone()
                    });
                }
                runs.push(Run {
                    text: EMOJI_MARK.to_string(),
                    emoji: Some((found.picture.clone(), found.text.clone())),
                    ..run.clone()
                });
                rest = &rest[at + found.text.len()..];
            }
            if !rest.is_empty() {
                runs.push(Run {
                    text: rest.to_owned(),
                    ..run
                });
            }
        }
        part.runs = runs;
    }
    body.jumbo = only_emoji(&body.plain().replace(EMOJI_MARK, "🙂"));
}

pub fn link_emoji(
    body: &mut Body,
    custom: &[selixyyap_core::chat::CustomEmoji],
    drawn: impl Fn(&str) -> bool,
) {
    for part in &mut body.parts {
        if part.shape == Shape::Code {
            continue;
        }
        let mut runs = Vec::with_capacity(part.runs.len());
        for mut run in part.runs.drain(..) {
            if let Some((_, name)) = &run.emoji
                && run.link.is_none()
            {
                run.link = custom
                    .iter()
                    .find(|emoji| &emoji.text == name)
                    .map(|emoji| selixyyap_core::emoji::card::custom_link(&emoji.id));
            }
            if run.code || run.hidden || run.link.is_some() || run.emoji.is_some() {
                runs.push(run);
                continue;
            }
            let mut plain = String::new();
            let mut rest = run.text.as_str();
            while let Some(next) = rest.chars().next() {
                let found = if could_be_emoji(next) {
                    Some(emoji_at(rest))
                        .filter(|&length| length > 0)
                        .map(|length| (length, &rest[..length]))
                } else if next == ':' {
                    shortcode_at(rest)
                } else {
                    None
                };
                if let Some((length, emoji)) = found.filter(|(_, emoji)| drawn(emoji)) {
                    if !plain.is_empty() {
                        runs.push(Run {
                            text: std::mem::take(&mut plain),
                            ..run.clone()
                        });
                    }
                    runs.push(Run {
                        text: emoji.to_owned(),
                        link: Some(selixyyap_core::emoji::card::unicode_link(emoji)),
                        ..run.clone()
                    });
                    rest = &rest[length..];
                    continue;
                }
                plain.push(next);
                rest = &rest[next.len_utf8()..];
            }
            if !plain.is_empty() {
                runs.push(Run { text: plain, ..run });
            }
        }
        part.runs = runs;
    }
}
