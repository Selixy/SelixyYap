# `stream_audio.rs`

Go Live's sound. Sharing: what every other application plays, mixed
into 20 ms Opus frames for the stream. SelixyYap's own sound is left out, so
viewers never hear the call echoed back, as Discord's client and Vesktop
do, and so are other Discord clients': their sound is a call too, which a
stream would echo back. [`crate::audio_io::others`] hears the applications.
Watching: the streamer's Opus, decoded and played ([`Player`]).

## `FRAME`

Samples of every channel in one 20 ms frame.

## `PRIMED`

An application's sound joins the mix once this much waits, which
absorbs the system delivering it in chunks.

## `BACKLOG`

The most kept for an application; older sound is dropped, so clock
drift never grows into delay.

## `BITRATE`

What Discord's client gives a stream's sound.

## `is_discord_client`

Whether an application, by its name or program, is SelixyYap or a Discord
client, whose sound is a call or a stream: SelixyYap's other workers, such as
one playing a watched stream, and Discord's own client and those built
on it.

## `Input`

One application's sound, waiting to be mixed.

## `Input::process`

The process playing it, when the system says.

## `Inputs`

Each monitored application's sound, by the system's number for it.

## `mix`

Mixes the next frame from every application with enough waiting into
`out`, interleaved stereo. False when none had any, so nothing plays.

## `listen`

Hears the other applications into `inputs` until `stop`.

## `Capture`

Captures and sends the stream's sound until dropped.

## `Capture::start`

Starts capturing other applications' sound and sending it as Opus.

## `Player`

Plays a watched stream's sound until its Opus frames end or it's
dropped, on the speakers the call uses.

## `Volume`

How loud a watched stream plays, which SelixyYap can change while it does.

## `scale`

Sets `pcm` to `volume`, clipping at full scale.

## `Player::start`

Plays `sounds` on `speakers`, or the default output, at `volume`, while
`hearing` is set: being deafened silences streams too.

## `let output = LastingOutput::<i16>::open(`

About 100 ms queued, which rides out the network's jitter.

## `let mut pcm = vec![0i16; RATE as usize / 1000 * 120 * CHANNE`

Opus's longest frame, 120 ms.

## `tests::captures_what_another_application_plays`

Plays a quiet tone with paplay and hears it through the monitor:
`SELIXYYAP_TEST_AUDIO=1 SELIXYYAP_TONE=/path/to/tone.wav cargo test --
--ignored captures_`, on a private PulseAudio.

## `tests::leaves_out_selixyyaps_own_sound`

Plays a quiet tone from this process, as SelixyYap plays a call, and hears
none of it.
With `SELIXYYAP_TEST_AUDIO=1`, on a private PulseAudio.

## `tests::plays_a_stream_at_its_volume`

Plays 400 ms of Opus silence on the default speakers, then ends with
the sound.

## `tests::plays_a_streams_sound_until_it_ends`

With `SELIXYYAP_TEST_AUDIO=1`, on a private PulseAudio.
