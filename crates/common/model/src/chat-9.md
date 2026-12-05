# `chat.rs` (9)

## `EmojiSet::id`

The server, by its server id.

## `EmojiSet::icon`

The address of the server's icon; see [`ChatServer::icon`].

## `wire_emoji`

`text` with each `:name:` of a usable custom emoji, outside code, in Discord's
form, `<:name:id>`. The first emoji of a name wins.

## `Reactor`

Someone who reacted to a message, as a list of them shows them.

## `Reactor::id`

Their user id.

## `Reactor::name`

Their name where the message is.

## `Reactor::username`

Their username; empty when it's their name.

## `Reactor::avatar`

Their avatar's address; empty for none.

## `Reactor::me`

It's this account.

## `Picture`

A decoded, size-limited preview. SelixyYap never hands undecoded media to the UI.

## `Picture::rgba`

The picture, or an animation's first frame.

## `Picture::animation`

What moves; none for a still.

## `Pixels`

A picture's RGBA pixels. Once the UI has said how to make its own buffers
([`set_pixel_buffers`]), they're made in one, which it shows without a
copy; until then, and without a UI, they're a plain vector.

## `PixelBuffer`

Memory a picture's RGBA pixels live in.

## `MakePixels`

Makes a buffer for a `width` by `height` picture holding `rgba`.

## `MovingFrames`

Makes every picture's pixels with `make` from now on.
A Lottie sticker's or a video's frames from its file, at a size.

## `VideoPictures`

A video's first frame and animation, or none when `data` isn't a video.

## `set_moving_pictures`

How Lottie stickers and videos are read, which the core decodes.

## `Pixels::buffer`

The buffer the pixels are in, when it's a `T`.

## `Animation`

An animation, kept as its file and decoded a frame at a time as it shows:
decoded whole, a few seconds of a GIF take tens of megabytes.

## `Animation::delays`

How long each frame shows, in milliseconds.

## `Animation::plays`

How many times its file says it plays, before holding its last frame;
0 for ever.

## `AnimationFile`

Where an animation's file is: in memory, or on disk, where SelixyYap keeps
the pictures it downloaded, and where it takes no memory.

## `AnimationFile::Kept`

As Discord's cache keeps it, perhaps encrypted.

## `AnimationFile::of`

`data`, or `kept` when that's its file.

## `AnimationReader`

An animation's file, read from the start.

## `Picture::frames`

An animation's frames from the first, as RGBA at the picture's size,
each decoded as it's taken; none for a still.

## `Picture::read_from`

Reads an animation's frames from `kept` from now on, rather than
keeping its bytes in memory: `kept` is the picture it was decoded
from, kept on disk. One of another size isn't, and is left alone.

## `Fetch`

Where an attachment of another messenger stands: its file is downloaded
as it shows, unless the conversation is one this account never wrote in.

## `Fetch::Done`

Nothing to download, or already done.

## `Fetch::Wanted`

Downloads as soon as it is on screen.

## `Fetch::Locked`

Waits for the Download button: the conversation isn't trusted.

## `Attachment::dimensions`

The full image's width and height, when the sender said.

## `Attachment::preview_failed`

The preview could not be downloaded or decoded; the file can still be saved.

## `Attachment::fetch`

Whether the file is still to come from a messenger's phone or servers.

## `Attachment::spoiler`

Marked as a spoiler: its picture is covered until clicked.

## `Attachment::video`

A video that plays in place of its picture, which is its poster:
[`Command::PlayVideo`].

## `Attachment::gif`

A GIF that can be a favourite: a linked one, or an attached `.gif`.

## `Attachment::url`

Its address on the web, which Copy Link and Open Link give, and from
which [`Command::CopyAttachment`] copies its picture. Only Discord's
attachments have one.

## `Attachment::description`

Its alt text, which a screen reader reads in place of the picture.

## `VideoCommand`

What [`Command::Video`] tells the video playing.

## `VideoCommand::Play`

Play, from the start once it ended.

## `VideoCommand::Seek`

Move to this many milliseconds in.

## `VideoCommand::Size`

Draw it to fit this many pixels, as when the window grows.

## `VideoCommand::Volume`

Play it this loud, from 0 to 1 as the slider stands, unmuted; 0
mutes it, keeping the level it had.
