# `chat.rs` (10)

## `Video`

The video playing in the conversation view.

## `Video::index`

Its attachment's index in the item's attachments.

## `Video::frames`

Its pictures, while it plays.

## `Video::duration_ms`

How long it plays, once the file says.

## `Video::size`

Its pictures' full width and height, once its file opens.

## `Video::loading`

Until its file opens.

## `Video::ended`

It played to its end.

## `Video::sound`

It has sound that plays.

## `Video::volume`

How loud it plays unmuted, from 0 to 1 as the slider stands.

## `Video::error`

Why it stopped, for the person.

## `VoiceMessage`

A voice message's recording as its sender's client described it.

## `VoiceMessage::duration_ms`

How long it plays, in milliseconds.

## `VoiceMessage::waveform`

How loud it is along its length, from 0 to 255.

## `VoicePlayback`

The voice message playing, or paused, in the conversation view.

## `VoicePlayback::loading`

Until its file downloads.

## `VoicePlayback::position_ms`

How far it has played, in milliseconds.

## `VoicePlayback::error`

Why it stopped, for the person.

## `VoiceTuning`

How fast and loud voice messages play, as the person last chose while
SelixyYap runs.

## `VoiceTuning::speed`

1, 1.5 or 2 times as fast, at the same pitch.

## `VoiceTuning::volume`

From 0 to 1 as the slider stands, kept while muted.

## `Placement`

Where an attachment's picture shows.

## `Placement::Message`

With the message's files and images.

## `Placement::Embed`

Large, in the message's embed at this index.

## `Placement::Thumbnail`

Small, beside the text of the embed at this index.

## `Placement::Sticker`

On its own, without a frame: a Discord sticker.

## `Placement::Component`

In the Discord component row with this slot: [`CardRow::Media`], or
beside a section's text, [`Beside::Thumbnail`].

## `Embed`

A Discord link preview or bot card. Empty texts are left out.

## `Embed::color`

The RGB colour of the bar down its side.

## `Embed::provider`

The site, such as "YouTube".

## `Embed::url`

Where the title leads.

## `Embed::description`

Markdown.

## `Embed::video`

Its large picture is a video's poster, which opens `url`.

## `EmbedField::value`

Markdown.

## `EmbedField::inline`

Shares a row with the inline fields beside it.

## `Card`

A Discord message's container of components, or a run of components
outside one, which shows without a frame.

## `Card::color`

The RGB colour of a container's accent bar.

## `CardRow::Text`

Markdown, and what a section shows beside it.

## `CardRow::Media`

The attachments placed [`Placement::Component`] with this slot: a
gallery's pictures, or a file.

## `CardRow::Separator`

A gap, and with `divider` a line across it.

## `CardRow::Select`

A menu, by what it shows before it's opened.

## `CardRow::Unknown`

Components of a kind SelixyYap can't show.

## `Beside`

What a section shows beside its text.

## `Beside::Thumbnail`

The picture placed [`Placement::Component`] with this slot.

## `CardButton`

An app's button. Only a link's does anything in SelixyYap: the others
would ask the app, which SelixyYap can't yet.

## `CardButton::label`

Its emoji, a custom one by `:name:`, then its label.

## `CardButton::url`

Where a link button leads.

## `CardButton::custom_id`

What its app knows it by, when using it asks the app.

## `CardButton::sku_id`

What a premium button offers in its app's store.
