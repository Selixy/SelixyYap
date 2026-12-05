# `audio_io.rs`

SelixyYap's own sound on this machine, outside LiveKit's calls: Discord voice,
the input meter, ringing, SelixyYap's sounds, and a stream's or a video's sound.
A device is named by its id from [`selixyyap_model::voice::State`], as LiveKit lists
it, and `None` is the system's default. Streams block on the caller's own
thread: [`Input::read`] waits for the microphone, and [`Output::write`] for
room in the speakers' queue. Samples go to the system as they are, with no
copy of their own.

Linux goes through PulseAudio, or PipeWire's PulseAudio server, and
Windows through WASAPI. Other systems have no sound here yet. Tests use
no device at all; see [`silence_audio`].

## `SILENCED`

Whether streams are kept off the system's devices; see
[`silence_audio`]. The core's own tests start so.

## `TEST_AUDIO`

The variable a test run sets to use the system's devices after all, as
the ignored device tests do, with `PULSE_SERVER` naming a private
PulseAudio of null sinks so nothing reaches real speakers.

## `silence_audio`

From now on, every stream this process opens is a silent stand-in that
takes and gives samples at a device's pace: nothing is heard, the
microphone isn't recorded, and other applications aren't listened to,
unless [`TEST_AUDIO`] is set. The window's tests call it as they make
its state, so no test reaches the speakers it runs beside.

## `endpoint`

The device's endpoint, as [`lasting`] follows it; none while silent.

## `raise_thread_priority`

Raises the calling thread to the priority audio threads run at, so a
busy machine, such as one running a game, doesn't hold up what plays:
MMCSS's "Pro Audio" task on Windows, which Discord's and browsers' audio
threads take, and real-time scheduling on Linux where the user's limits
allow it. Otherwise the thread carries on as it was. It lasts until the
thread ends.

`thread` names it for the log, which says at info level whether it was
raised, and for [`NO_PRIORITY`], which leaves it at normal priority.

## `raise_capture_priority`

Raises the calling thread as [`raise_thread_priority`] does, a step below
the threads that play, for a microphone's thread and its processing:
MMCSS's "Audio" task on Windows. Above every ordinary thread, such as
a game's or a stream's encoder, it doesn't hold up what plays.
[`NO_PRIORITY`] knows it as `microphone`.

## `Priority`

Which audio threads a thread joins in priority.

## `Priority::Playback`

Threads that play: a call's and the speakers'.

## `Priority::Capture`

A microphone's.

## `NO_PRIORITY`

Leaves audio threads at normal priority, to tell whether raising them is
what goes wrong on a machine: `1` or `all` for every one, or a list of
them, such as `call,speakers,microphone`.

## `priority_off`

Whether [`NO_PRIORITY`]'s value leaves `thread` at normal priority.

## `FullSpeed`

Keeps the whole process running at full speed while held, as a call
needs with its window in the background: on Windows the process opts
out of power throttling (EcoQoS), which Windows 11 may otherwise give a
minimized or hidden window's process, putting its threads on efficient
cores at a low clock, and Windows' timer wakes it every millisecond
rather than every 15.6, minimized or not. Elsewhere it changes nothing.
Holds nest; the last one dropped gives the system its default back.

## `set_windows_effects`

Lets Windows run its microphone effects, a driver's noise suppression or
beamforming, on microphones that open from now on, and on a call's within
a couple of seconds. Off, microphones open in raw mode, which skips them,
where the device offers it. Elsewhere it changes nothing.

## `AVAILABLE`

Whether this system has sound here.

## `RATE`

The rate every stream runs at, unless it asks for another.

## `Sample`

A sample a stream carries: 16-bit integers or 32-bit floats, in the
machine's own byte order.

## `Format`

What a stream carries.

## `Format::bytes`

The bytes `duration` of this takes.

## `bytes`

Samples as the bytes they're made of.

## `Output`

Speakers SelixyYap plays to, until dropped.

## `Output::open`

Opens `speaker` for `channels` at `rate`. The system lists the stream
as `name`. Writing waits once about `queue` is waiting to play, or
what the system chooses for none.

## `Output::open_or_default`

As [`Output::open`], but speakers that are gone or won't open give way
to the default ones.

## `Output::write`

Queues interleaved samples to play, waiting while the queue is full.

## `Output::drain`

Waits until everything queued has played.

## `Output::flush`

Drops everything queued and not yet played.

## `Output::latency`

How long until what's written now is heard.

## `Input`

A microphone SelixyYap records, until dropped.

## `Input::open`

Opens `microphone` for `channels` at `rate`, delivering about
`fragment` at a time. The system lists the stream as `name`.

## `Input::read`

Fills `samples` with what the microphone hears next, interleaved,
waiting for it.

## `Heard`

What [`others`] hears from the other applications playing.

## `Heard::Started`

An application started playing, from this process when the system says.

## `Heard::Samples`

Interleaved stereo at [`RATE`] from one.

## `others`

Hears what every other application plays, at [`RATE`] in stereo, on a
thread of its own until `stop`. SelixyYap's own processes are left out. On
Linux each application comes on its own, and those whose name or program
`skip` picks are left out too; Windows mixes them all into one.
Returns once it hears, or with why it can't.

## `tests::hears_what_it_plays`

Plays a tone on the default speakers and hears it on the default
microphone, which must be what the speakers play, as on a private
PulseAudio whose only devices are null sinks.

## `tests::play_tone`

Plays a second of a 440 Hz tone on the default speakers.
