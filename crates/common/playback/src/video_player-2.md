# `video_player.rs` (2)

## `tests::sound_keeps_ahead_while_pictures_wait`

In a file, sound trails the pictures it plays with, by up to a
second. With pictures queued and none shown yet, the decoder still
reads on to the sound that plays with them.

## `tests::opens_from_an_index_at_the_end`

An MP4 whose index comes last, as OBS and many recorders write them,
opens from its last bytes, before the rest arrives: its read past
the pictures reports the byte it needs.
