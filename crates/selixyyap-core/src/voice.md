# `voice.rs`

One persistent voice connection, owned by a native thread rather than the UI.
Discord calls live in `discord_voice`; this module runs the one joined,
and lists the devices it uses.

## `Calls`

The networks whose voice channels can be joined, one call at a time.

## `Calls::discord`

The session lease holds the SDK store lock until native departure finishes.
The linked Discord account, which linking or unlinking changes while
SelixyYap runs.

## `Controller::start_remembering`

Starts with the devices chosen earlier on this machine, and saves each
new choice to `devices`, a file that never leaves it.

## `Controller::command`

Starts the worker again after `stop`, as after a failed sign-out.

## `Controller::drop`

Shutdown is bounded by the join and departure deadlines. Keep the
process alive long enough to leave Matrix and release audio devices.

## `trim_after_call`

glibc keeps the heap a call freed for reuse, 17-20 MiB in a call
with the microphone on, so SelixyYap would stay at its size in the call.
Return it once the call has finished freeing it: its audio threads and
connections close on their own after it ends, and a Discord call had freed
everything 2 s after leaving. Turning a camera off frees its picture
buffers the same way.

## `join`

One call, from joining until leaving, on the network the channel is from.

## `DEVICES`

The file in SelixyYap's data folder that remembers the chosen devices.

## `Chosen`

The devices and stream quality chosen on this machine, kept beside its
other local files.

## `list_devices`

The system's devices, listed without opening any of them.

## `device_id`

WebRTC's PulseAudio devices have no GUID, and LiveKit selects only by GUID,
which would always pick the first device. Those devices go by name instead,
as `name:` and the name WebRTC reports.

## `device_tests::opens_every_listed_device`

Opens every microphone and speaker LiveKit lists by its id, and
reads and writes a little on each.
