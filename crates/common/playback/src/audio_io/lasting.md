# `lasting.rs`

Streams that outlast their device, for calls: Bluetooth headphones that
drop out and come back, or a default device the system changes. When a
write or read fails, the stream opens again on its device, or on the
default while that's gone; every [`LOOK`] it also sees whether it's on the
endpoint it would open now, and moves there if not, so it goes back to
the chosen device once that returns, and follows the default on Windows,
whose streams stay where they opened. A microphone opens again too once
[`super::set_windows_effects`] changes. While no device opens at all, the
stream keeps time with silence.

## `LOOK`

How often a stream sees whether it's on the endpoint it should be.

## `RETRY`

How soon to try again while no device opens.

## `Endpoint`

[`super::endpoint`], or a test's stand-in.

## `Lasting`

A stream, the device it's for, and the endpoint it's on.

## `Lasting::on`

As `endpoint` names it.

## `Lasting::effects`

Whether a microphone opened with Windows' effects.

## `Lasting::look`

When to look again.

## `Lasting::reopen`

Opens the device, or the default if it won't, for a stream that
should be on `should`.

## `Lasting::stream`

The stream to use now, after opening it again if it's gone or on
another endpoint than it should be; none while no device opens.

## `Lasting::effects_wanted`

Whether the stream should be open with Windows' effects: only a
microphone has a choice.

## `Lasting::lost`

The stream failed: it opens again at the next use.

## `length`

How long `samples` of interleaved `channels` at `rate` take to play.

## `LastingOutput`

Speakers that outlast their device; see the [module](self).

## `LastingOutput::open`

As [`Output::open_or_default`]: fails only if neither the speakers
nor the default open.

## `LastingOutput::write`

Queues interleaved samples to play, as [`Output::write`]; while no
speakers open, waits as long as they'd have played instead.

## `LastingOutput::drain`

Waits until everything queued has played.

## `LastingInput`

A microphone that outlasts its device; see the [module](self).

## `LastingInput::open`

As [`Input::open`], or the default microphone if that won't open.

## `LastingInput::read`

Fills `samples` with what the microphone hears next, as
[`Input::read`]; with silence, as slowly as it would come, while no
microphone opens.

## `tests::CONNECTED`

The devices connected, as the test's sound server has them: the
headphones and the speakers, which are the default.

## `tests::endpoint`

The headphones while they're connected, each time anew, as
PulseAudio numbers them; the default speakers otherwise.

## `tests::open`

A stream opened on a device, or on the default speakers.
