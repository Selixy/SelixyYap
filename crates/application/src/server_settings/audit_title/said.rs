use selixyyap_i18n::i18n::tr;
use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Piece {
    Text(String),
    Bold(String),
    Time(u64),
}

pub(crate) fn number(value: &Value) -> Option<u64> {
    value.as_u64().or_else(|| value.as_str()?.parse().ok())
}

pub(super) fn said(template: &str, values: &[(String, bool)]) -> Vec<Piece> {
    let mut pieces = Vec::new();
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let close = rest[open..].find('}').map(|close| open + close);
        let value = close
            .and_then(|close| rest[open + 1..close].parse::<usize>().ok())
            .and_then(|place| values.get(place));
        let (Some(close), Some(value)) = (close, value) else {
            pieces.push(Piece::Text(rest[..=open].to_owned()));
            rest = &rest[open + 1..];
            continue;
        };
        if open > 0 {
            pieces.push(Piece::Text(rest[..open].to_owned()));
        }
        pieces.push(match value {
            (value, true) => Piece::Bold(value.clone()),
            (value, false) => Piece::Text(value.clone()),
        });
        rest = &rest[close + 1..];
    }
    if !rest.is_empty() {
        pieces.push(Piece::Text(rest.to_owned()));
    }
    pieces
}

pub(super) fn counted(count: u64, (one, other): (&'static str, &'static str)) -> String {
    let text = if count == 1 { tr(one) } else { tr(other) };
    text.replace("{n}", &count.to_string())
}
