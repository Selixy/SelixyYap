# `push_to_talk.rs`

Push-to-talk: in this input mode a call sends the microphone only while a
key is held, and for a short release delay after, rather than when the
voice gate hears speech. A push-to-mute key, held, sends nothing in either
mode. The desktop watches the keys and calls [`hold`] and [`hold_mute`];
Discord's microphone asks [`sending`] each 10 ms block, and a Matrix call
waits on [`changed`]. Both read atomics, so a block allocates nothing.

## `DEFAULT_RELEASE_DELAY`

How long the microphone keeps sending after the key comes up unless
changed, in milliseconds, as Discord's own default.

## `MOST_RELEASE_DELAY`

The longest release delay Discord's slider offers, in milliseconds.

## `RELEASED`

When the key last came up, in milliseconds since [`START`].

## `CHANGES`

Ticks whenever the mode or the key changes, for a call that waits on it.

## `set_on`

Chooses push-to-talk, or voice activation, for every call; a call going on
switches at once.

## `on`

Whether calls are in push-to-talk.

## `set_release_delay`

Sets how long the microphone keeps sending after the key comes up, in
milliseconds, up to [`MOST_RELEASE_DELAY`].

## `hold`

The key went down or came up. Repeats change nothing.

## `held`

Whether the key is down now.

## `hold_mute`

A push-to-mute key went down or came up. While one is held the microphone
sends nothing, in push-to-talk or voice activation, as Discord's Push to
Mute; it comes back with no release delay.

## `muting`

Whether a push-to-mute key is down now.

## `sending`

Whether the microphone sends now: no push-to-mute key is held, and the
push-to-talk key is down, or came up less than the release delay ago.
Outside push-to-talk the voice gate decides when nothing mutes it.

## `transmits`

Whether to send with the key `held`, or released `since` ago.

## `changes`

A receiver that sees each change of mode or keys from now on.

## `changed`

Waits until [`sending`] may have changed: the mode or the key changed, or
the release delay ran out.

## `Talk`

Push-to-talk for Discord's microphone, block by block: whether each 10 ms
block is sent. It counts blocks rather than reading the clock, so the
release delay is in the microphone's own time.

## `Talk::left`

Blocks still to send after the key came up.

## `Talk::block`

One 10 ms block with the key `held` or not; whether to send it.

## `release_delay_ms`

The release delay in milliseconds, for [`Talk`].
