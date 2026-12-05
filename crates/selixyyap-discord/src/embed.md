# `embed.rs`

Discord's embeds: the link previews Discord makes from a page's Open Graph
tags, and the cards bots post. Their pictures come through Discord's media
proxy, so showing them never contacts the linked site. See
<https://docs.discord.food/resources/message#embed-object>.

## `THUMBNAIL_SIZE`

The size thumbnails beside an embed's text are downloaded at: twice what
they show at, for high-DPI displays.

## `Embed`

An embed as a card. Its pictures are among the message's attachments,
placed with [`Shown::Embed`] and [`Shown::Thumbnail`].

## `Embed::color`

The RGB colour of the bar down its side.

## `Embed::provider`

The site, such as "YouTube".

## `Embed::url`

Where the title leads.

## `Embed::description`

Discord Markdown with mentions still as `<@id>`.

## `Embed::footer`

The footer, with the embed's date after it.

## `Embed::video`

A video's: its large picture is the video's poster, which opens the
video at `url` rather than in the image viewer.

## `Field::value`

Discord Markdown.

## `Field::inline`

Shares a row with the inline fields beside it.

## `text`

A text field that may be missing, null or blank.

## `EMBED_WIDTH`

The most an embed's picture shows at; Discord keeps these smaller than an
attached picture.

## `picture`

A picture of an embed as an attachment, when Discord's proxy has it.

## `gif`

A GIF link's picture, which plays from the GIF's video. Tenor, Giphy
and others send GIFs as MP4s, which SelixyYap shows as GIFs, as Discord does:
the media proxy serves them whole. The picture, a still, stands in when
the video can't play. The file is the video, by its own name. Without a
video the proxy has, the picture plays, if it moves.

## `file_name`

The last part of an address's path, such as `cat.png`.

## `Parsed`

A message's embeds as cards, and their pictures as attachments to add
after the message's own. An image or GIF linked on its own shows like an
attached one, without a card; `hides` is that link, which Discord leaves
out of the message's text when it's all the text there is.

## `tests::link_previews_become_cards_with_their_pictures`

The GIF plays from its MP4, its picture standing in if it can't,
and saves as the MP4.
