# copy.rs

What Copy Image puts on the clipboard: a picture's first frame, which
arboard offers as a PNG.

On Linux the clipboard holds a picture only while the app that copied it
answers for it, so a thread does that until something else is copied.

## `picture`

Puts `file`, a picture as it was downloaded, on the clipboard.

## `tests::copies_a_picture_to_the_desktop_clipboard`

Copies a picture to the desktop's clipboard, for checking by hand:
paste it elsewhere while the test waits.
