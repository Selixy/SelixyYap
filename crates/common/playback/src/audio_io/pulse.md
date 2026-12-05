# `pulse.rs`

Sound through PulseAudio, or PipeWire's PulseAudio server.

## `REALTIME`

Real-time priority for SelixyYap's audio threads: above every ordinary
thread, and below PipeWire's own, which run at 88 or more. A
microphone's thread runs a step below those that play.

## `raise_priority`

Says how it raised the calling thread, or why it couldn't.

## `full_speed`

Linux neither throttles a background window's process nor needs a
finer timer.

## `source`

The PulseAudio source behind a WebRTC device: its first entry is the
default source, prefixed "default: ", and the rest are the sources that
are not monitors, by description.

## `sink`

The PulseAudio sink behind a WebRTC playout device, named the same way.

## `endpoint`

The sink or source a stream for `id` would open now, by its name and
index, which a device gets anew each time it comes back: the server moves
a stream to another device when its own goes away, and leaves it there
when that returns. Empty for the default, which streams follow anyway.

## `Listed`

A sink or source as the server lists it.

## `list`

Every sink, or every source that is not a monitor.

## `others`

What other applications play, for Go Live's sound.

## `others::others`

Monitors each application's playback stream on its own
(`pa_stream_set_monitor_stream`, as pavucontrol's level meters do).

## `others::Change`

What PulseAudio's callbacks found, handled after each dispatch so
no callback touches the context.

## `others::Change::Check`

A playback stream appeared or changed: look it up.

## `others::Change::Found`

A playback stream, the sink it plays on, and its process.

## `others::Change::skipped`

An application to leave out.

## `others::Change::Monitor`

The monitor source of the sink a stream plays on.

## `others::monitor`

Records one playback stream from the monitor source of its sink, as
48 kHz stereo floats.

## `others::forget`

Stops recording a playback stream.
