# `ring.rs`

The sounds of a DM call ringing: an incoming call's ring, and the
ringback heard while ringing someone else. Each repeats until dropped,
on the speakers chosen for calls.

## `Tone::Incoming`

Someone is calling this account.

## `Tone::Outgoing`

This account is ringing someone who hasn't answered yet.

## `pattern`

One repetition of a tone, mono at 48 kHz: its notes, then a pause.

## `Ringer`

Plays a tone over and over until dropped.

## `Ringer::start`

Starts ringing on `speaker`, a device id as in [`crate::voice::State`],
or the default output.

## `CHUNK`

20 ms at a time.
