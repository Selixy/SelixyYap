# `chat.rs` (25)

## `plain_snippet`

The first line of a Markdown body as plain text, for reply quotes.

## `notification_text`

A Markdown body as plain text for a notification: its paragraphs and list items on
lines of their own, cut at about 300 characters.

## `ProfileFrame`

A profile frame as the shop describes it; see `selixyyap_discord::profile::Frame`.

## `ProfileFrame::layers`

Its pictures, the back ones first.

## `ProfileFrame::inner_width`

The card's width its pictures are drawn for; the other measures are in the
same pixels.

## `ProfileFrame::overflow_top`

How far it reaches above the card.

## `ProfileFrame::overflow_bottom`

How far it reaches below the card.

## `ProfileFrame::overflow_horizontal`

How far it reaches past each side of the card.

## `Event::ProfileTheme`

The two colours of `user`'s avatar, for a profile with Nitro that sets no
theme of its own, which come after [`Event::Profile`].
