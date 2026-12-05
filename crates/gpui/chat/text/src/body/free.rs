use selixyyap_core::chat::CustomEmoji;
use selixyyap_markdown::{Body, parse, with_emoji};

use super::Tone;

pub fn markdown_body(markdown: &str, emoji: &[CustomEmoji]) -> Body {
    let mut body = parse(markdown, &[], Tone::Mention.rgb(), "", |_| true);
    with_emoji(&mut body, emoji);
    body
}
