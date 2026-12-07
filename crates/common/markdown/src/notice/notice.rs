use super::title::poll_title;
use crate::*;

pub const AUTHOR_LINK: &str = "selixyyap:author/";
pub const JUMP_LINK: &str = "selixyyap:jump/";
pub const PINS_LINK: &str = "selixyyap:pins";

pub fn notice(message: &ChatMessage, notice: &Notice, text: u32, muted: u32) -> Body {
    let strong = |words: &str, rgb: u32, link: Option<&str>| {
        let words = format!("**{}**", links::escape_markdown(words));
        let words = match link {
            Some(link) => format!("[{words}](<{link}>)"),
            None => words,
        };
        format!("<font color=\"#{:06x}\">{words}</font>", rgb & 0xff_ffff)
    };
    let sender = selixyyap_core::discord::sender_user(&message.sender).unwrap_or(&message.sender);
    let profile = (!sender.is_empty()).then(|| format!("{AUTHOR_LINK}{sender}"));
    let author = strong(
        &message.author,
        message.color.unwrap_or(text),
        profile.as_deref(),
    );
    let what = match &notice.kind {
        NoticeKind::PollResult(_) => String::new(),
        NoticeKind::Pinned(item) => {
            let jump = item.as_ref().map(|item| format!("{JUMP_LINK}{item}"));
            i18n::fill(
                tr("markdown.pinned_to_this_channel_see_all"),
                &[
                    &strong(tr("markdown.a_message"), text, jump.as_deref()),
                    &strong(tr("markdown.pinned_messages"), text, Some(PINS_LINK)),
                ],
            )
        }
        _ if notice.text.starts_with('\'') => links::escape_markdown(&notice.text),
        _ => format!(" {}", links::escape_markdown(&notice.text)),
    };
    let line = match &notice.kind {
        NoticeKind::PollResult(outcome) => {
            let jump = outcome.item.as_ref().map(|item| format!("{JUMP_LINK}{item}"));
            let title = strong(&poll_title(&outcome.question), text, jump.as_deref());
            i18n::fill(tr("markdown.poll_closed_by"), &[&author, &title])
        }
        _ => format!("{author}{what}"),
    };
    let mut runs = inline(&line);
    runs.push(Run {
        text: format!("  {}", message.time),
        color: Some(muted),
        ..Run::default()
    });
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

pub fn spacing(blocks: &[Block], index: usize) -> (f32, f32) {
    const QUOTE: f32 = 4.0;
    let block = &blocks[index];
    let before = index.checked_sub(1).map(|index| &blocks[index]);
    let starts_quote = block.quoted && !before.is_some_and(|before| before.quoted);
    let first = before.is_none() || starts_quote;
    let top = match block.kind {
        Kind::Heading(3) if first => 4.0,
        Kind::Heading(_) if first => 8.0,
        Kind::Heading(_) => 16.0,
        Kind::Code => 6.0,
        Kind::Text | Kind::Subtext => 0.0,
    };
    let below = |kind: Kind| {
        if matches!(kind, Kind::Heading(_)) {
            8.0
        } else {
            0.0
        }
    };
    match before {
        None if block.quoted => (QUOTE, top),
        None => (top, 0.0),
        Some(before) if starts_quote => (QUOTE.max(below(before.kind)), top),
        Some(before) if block.quoted => (0.0, top.max(below(before.kind))),
        Some(before) if before.quoted => (QUOTE.max(top), 0.0),
        Some(before) => (top.max(below(before.kind)), 0.0),
    }
}
