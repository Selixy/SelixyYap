# paste

What Ctrl+V in the composer finds on the clipboard: files copied in a file
manager, a picture copied from a browser or a screenshot tool, or else text,
which the composer pastes itself.

A picture keeps the bytes it was copied as, PNG, GIF, WebP or JPEG, so a
GIF stays animated. On Wayland the clipboard is read through the
data-control protocol, and on X11 its owner is asked for the CLIPBOARD
selection. On Windows the formats come by the names apps register for them,
and a picture copied only as a bitmap is saved as PNG. Elsewhere arboard
reads it; its pictures arrive as pixels and are saved as PNG.

The CLIPBOARD selection, asked of its owner as the ICCCM has it: its
targets, then the one SelixyYap takes, each into a property on a window
of SelixyYap's own. Data too big for one request comes in parts (INCR).
Text comes before pictures, as office suites offer a picture of the
cells or text they copy.

Files from `CF_HDROP`; then text, which the composer pastes, since
office suites put a bitmap of the cells or text they copy beside it;
then a picture as it was copied, under the names apps register for
each type (Snipping Tool and browsers register "PNG"); then a bitmap,
which nearly every app copying a picture puts.

## `Clipboard::Picture`

A picture's file contents, and the extension for its type.

## `Clipboard::Other`

Text, or nothing SelixyYap can attach.

## `PICTURES`

Picture types Discord shows inline, best first, with their extensions.

## `read`

Reads the clipboard. Blocks while the copying app sends its data, so it
runs off the UI thread; SelixyYap itself may be that app.

## `png`

Pixels as a PNG file to attach.

## `x11::PATIENCE`

How long the clipboard's owner may take to answer, or to send the
next part.

## `x11::Reader::get`

The clipboard as `target`, or `None` if its owner can't give it.

## `windows::is_type`

Whether `name`, a registered clipboard format, is the picture type `kind`.

## `windows::Open`

The clipboard, open for reading until dropped.

## `windows::Open::formats`

Its formats, in the order the copying app put them, those Windows
makes from them last; with the names of registered ones.

## `windows::Open::data`

The format's data, read in place while the clipboard stays open.

## `bitmap`

Decodes a device-independent bitmap, Windows' clipboard picture: a
`BITMAPINFOHEADER` or a later version of it, then a colour table or
masks, then the pixels. 32-bit pixels without masks may carry alpha in
their unused fourth byte, as Chromium's do, which image's decoder would
drop, so they're read here. A bitmap whose alpha is zero throughout is
opaque.

## `files`

The existing local files a `text/uri-list` names.

## `tests::reads_local_files_from_a_uri_list`

A `text/uri-list` is X11's and Wayland's, so a path in one is written
as they offer it, as a URI; the desktop's own clipboard names files
another way.

## `tests::v5_header`

A `BITMAPV5HEADER` for a 2×2 bitmap, with these masks.

## `tests::BGRA`

Two rows of two BGRA pixels, the bottom row first.

## `tests`

bottom: red at half alpha, green

top: blue, white fully transparent

top

bottom

## `tests::reads_the_desktop_clipboard`

Reads the desktop's clipboard, for checking by hand: copy files or a
picture, then run with `--ignored --nocapture`.
