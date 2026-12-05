# `voice.rs`

A call as the window sees it: its people, devices, streams and commands.

## `Participant::person`

Who they are across calls, by Discord user id or Matrix user id, as
`volume` remembers them.

## `Participant::deafened`

Not hearing the call. MatrixRTC doesn't share this, so in SelixyYap calls
only this account's own shows.

## `Participant::server_muted`

Muted or deafened by a Discord server, which shows in red; `muted`
and `deafened` say so too.

## `Participant::connected`

False after this participant's media connection disappeared, for
example when their client crashed. Their membership stays listed until
it expires. A participant who never unmuted shows no media connection.

## `Participant::problem`

Why audio may not flow with this participant, if SelixyYap can tell.

## `Participant::streaming`

Sharing their screen.

## `Participant::video`

Their camera, while it's on and the call can show it.

## `Participant::avatar`

The address of their avatar; see [`crate::chat::DiscordCommand::Pictures`].

## `Sharing`

Sharing this account's screen in the call.

## `Sharing::frames`

What's being shared, as the UI previews it.

## `Sharing::viewers`

Who watches it, by user id, as Discord lists them.

## `Watching`

Watching someone's stream in the call.

## `Watching::user`

Their user id, as in [`Participant::id`].

## `Watching::opening`

Until the first picture shows.

## `Watching::frames`

Their stream's pictures, once the worker has started.

## `Watching::viewers`

Who watches it, this account included, by user id, as Discord lists
them.

## `Resolution`

How large a shared screen is sent, as Discord's client offers.

## `Resolution::Source`

The screen's own size, up to 4K.

## `StreamQuality`

How a screen is shared: chosen before going live, and remembered.

## `StreamQuality::fps`

Frames a second: 15, 30 or 60.

## `StreamQuality::high_quality`

A sharper picture from more of the encoder's work, at about twice
the CPU.

## `SharePhase::Choosing`

The system's dialog is asking what to share.

## `SharePhase::Starting`

Captured, while Discord starts the stream and the video connects.

## `SharePhase::Live`

Others in the call can watch.

## `LinkStats`

How the call's connection is doing, as Discord's client shows it: the
pings over the last few minutes, oldest first, in milliseconds; the
percentage of this account's packets lost on the way; and the voice
privacy code, 30 digits, while the call is end-to-end encrypted.

## `LinkStats::stream`

The screen this account shares, while it's live.

## `StreamStats`

How this account's shared screen goes out, as its stream worker reports
it each second: the encoder ("h264_nvenc", "x264"), the codec Discord
chose ("H264"), the size and frame rate sent, the kbit/s aimed for and
sent in the last second, and the keyframes viewers asked for and the
packets resent to them since the stream started.

## `Link`

Reads the call's [`LinkStats`], which the call measures all along and
the UI copies out only while it shows them.

## `Quality`

How good the call's connection is, as Discord's client grades it for its
signal icon.

## `Quality::of`

Bad past 500 ms or 10% of packets lost, average past 250 ms or 5%.

## `CameraPhase`

This account's camera in a call.

## `CameraPhase::Starting`

Opening the camera, until its first picture.

## `CameraPhase::On`

Filming into the call.

## `State::camera`

The chosen camera's id; none for the first one.

## `State::warning`

A problem that leaves the call usable, such as a participant who has
not received this device's audio key.

## `State::quality`

How the next screen share is sent.

## `State::camera_phase`

This account's camera, turned on or starting.

## `State::can_film`

The call carries camera video, so the camera can be turned on.

## `State::link`

The call's connection, while it measures how it's doing, and how
good it is.

## `State::end_to_end`

Media leaves end-to-end encrypted.

## `State::soundboard`

The soundboard's sounds this account may play in the call, in
groups; none where the call has no soundboard, and empty while they
load.

## `JoinSound`

A join sound the Discord account's settings give.

## `JoinSound::server`

The server it plays in; none for every server without its own.
