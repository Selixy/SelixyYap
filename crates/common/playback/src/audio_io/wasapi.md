# `wasapi.rs`

Sound through WASAPI in shared mode. The audio engine converts between a
stream's format and the device's, and signals an event as it plays or
records; reading and writing wait for it on the caller's thread, and copy
straight between the caller's samples and the engine's buffer.

Microphones open in raw mode unless [`super::set_windows_effects`] says
otherwise: Windows then skips the effects it, or a driver, would run on
them ("device default effects", "audio enhancements"), whose noise
suppression muffles a voice that SelixyYap's own suppressor works on again.
A device without raw mode opens with its effects.

WebRTC's Windows device module names each device by its endpoint id, as
`IMMDevice::GetId` gives it, so a device id opens the endpoint directly.

## `Mmcss`

A thread's place in an MMCSS task, given back as it ends.

## `raise_priority`

Threads that play join "Pro Audio", MMCSS's highest category, as
Discord's and browsers' do; a microphone's joins "Audio", the category
below, which is still above every ordinary thread. Says how it raised
the calling thread, or why it couldn't.

## `full_speed`

Opts this process out of power throttling and asks for a 1 ms timer, or
gives both back to the system. Windows 11 may run a process whose window
is minimized or hidden at EcoQoS, on efficient cores at a low clock, and
ignores its timer resolution, unless it opts out
(`PROCESS_POWER_THROTTLING_EXECUTION_SPEED` and
`PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION`, both cleared). With
the 1 ms timer, a call's 20 ms ticks come on time rather than on the
default 15.6 ms clock. Windows before 10's 1709 update doesn't know the
setting, and keeps only the timer.

## `DEFAULT_QUEUE`

What a stream without a queue of its own keeps queued.

## `RECORDING`

The least a microphone's buffer holds, so a reader that's a little late
loses nothing.

## `SILENCE_MS`

The engine signals every few milliseconds while a stream runs; this long
without a signal means the device went away.

## `Apartment`

Each thread that opens or uses a stream joins COM's multithreaded
apartment, in which the engine's objects work from any of its threads.

## `device`

The endpoint behind a device id, or the default one for `None`.

## `endpoint`

The endpoint a stream for `id` would open now, by its id: the device's
own while it's connected, and otherwise the default's, which Windows
changes as devices come and go while streams stay where they opened.
Empty if there's none.

## `hundred_nanoseconds`

In WASAPI's 100 ns units.

## `Stream`

An initialized shared-mode stream and the event its engine signals.

## `Stream::buffer`

The engine's buffer, in frames.

## `Stream::open_raw`

As [`Self::open`], skipping the device's effects where it can, or
with them where it can't.

## `Stream::initialize`

Starts `client` as a stream, with `flags` besides the usual ones.

## `Stream::padding`

Frames waiting in the engine's buffer.

## `Stream::wait`

Waits for the engine to play or record more.

## `Output::queue`

The most kept queued, in frames: what was asked, though the engine's
buffer may be larger.

## `Input::left`

The end of the last packet, which the last read had no room for.

## `Input::gaps`

How often the engine said audio was lost, as when the reader fell
so far behind that the buffer overflowed.

## `others`

Other applications' sound, through process loopback: one stream of
everything the system plays but SelixyYap's own processes, from Windows 10's
2004 update on. It can't leave out other applications, so `skip` has no
effect here.

SAFETY: an initialized client.

## `others::LISTENING`

What a packet of other applications' sound holds at most.

## `others::STOP_CHECK_MS`

How often the capture thread looks for `stop` while nothing plays.

## `others::hear`

Passes on what the stream hears until `stop`.

## `others::Activated`

Signals once Windows has made the loopback stream.

## `others::activate`

A loopback stream of everything but `process` and the processes it
started.

## `others::selixyyap_process`

The process whose tree is SelixyYap's own: the SelixyYap that started this
stream worker, or this process when it's SelixyYap itself.
