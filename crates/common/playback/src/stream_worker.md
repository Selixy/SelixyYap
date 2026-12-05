# `stream_worker.rs`

Go Live runs in a worker process, `selixyyap --stream-worker`, so screen
capture, video codecs and stream connections take memory only while
sharing or watching: the process exits when that stops and the memory
goes with it. Each worker shares this account's screen or shows one
other person's stream.

SelixyYap starts the worker with one [`Job`] as a JSON line on its standard
input, and reads [`Report`]s back from its standard output. Once Discord
has started the stream, a [`Control::Send`] line hands the worker the
stream's server, and it sends the video there; a [`Control::Switch`] line
shares another screen, window or camera on the same stream. A `stop` line, or
closing its input, ends the job. Frames go to the UI through [`selixyyap_media::frames`].

## `ARGUMENT`

The argument that starts SelixyYap as a stream worker.

## `FRAME_LINES`

Set for a worker whose UI wants to be woken for each frame: it then says
so on its reports' line ([`selixyyap_media::frames::FRAME_LINE`]).

## `SHARE_WIDTH`

The largest frame shared at 1080p. Discord's own client trials 1080p at
30 fps for accounts without Nitro, up to 5 Mbit/s (its "frontier tuning"
experiment); larger screens are scaled down to it.

## `PREVIEW_WIDTH`

The largest preview of the shared screen the UI shows.

## `WATCH_WIDTH`

The largest picture shown of someone else's stream; larger ones are
scaled down to it.

## `THUMBNAIL_WIDTH`

The largest preview Discord shows of a stream, and how often its client
sends a new one.

## `MOVE_GRACE`

How long a shared stream whose connection ended waits for a server
Discord moved it to.

## `SENDING_EVERY`

How often a shared screen reports how it goes out, for the call's details.

## `Job::Share`

Captures `source`, writing frames that fit `width` by `height` to the
frames file at `frames`.

## `Job::effort`

How hard the encoder works on each frame.

## `Job::hardware`

Encoding on the GPU's encoder, where it has one.

## `Job::Watch`

Receives and decodes the stream at `server`, writing pictures that
fit `width` by `height` to the frames file at `frames`.

## `Job::speakers`

Where the stream's sound plays: the call's speakers, or the
default output.

## `Job::deafened`

Deafened in the call, so the stream's sound stays quiet.

## `Job::volume`

How loud its sound plays; see [`selixyyap_model::volume`].

## `Job::Play`

Plays the video file at `file`, which may still be downloading,
writing pictures that fit `width` by `height` to the frames file at
`frames`; see [`crate::video_player`].

## `Job::size`

Its size, when known before it's downloaded.

## `Job::Glance`

Takes a picture of each screen in `screens`, by the ids [`shareable`]
listed them with, scaled down to fit `width` by `height`, for the
share menu to show. Each comes as a [`Report::Screen`].

## `Job::kind`

What the job is, for the log.

## `Job::bounds`

The size its pictures fit in.

## `Source::Screen`

A screen or window the person picks in the system's dialog, or what
they picked from [`shareable`] where there's none.

## `Source::Display`

A screen by the id [`shareable`] listed it with.

## `Source::Window`

A window by the id [`shareable`] listed it with.

## `Source::Camera`

A camera by its id in [`selixyyap_media::camera::list`], such as OBS's virtual
camera.

## `Source::TestPattern`

Moving colour bars, for testing without a screen to capture.

## `portal_picks`

Whether the system's dialog, the screen sharing portal, picks the screen or
window to share, rather than SelixyYap listing them: in a Wayland session.
libwebrtc captures through the portal only there, and through X11 in any
other Linux session, as it decides by the same variables; its X11
capturers list what there is, as Windows' do. XFCE, for one, has no
screen sharing portal on X11.

## `wayland_session`

Whether a session of this `kind`, in `XDG_SESSION_TYPE`, with a Wayland
display named or not, is one libwebrtc captures through the portal in.

## `Shareable`

A screen, window or camera [`shareable`] lists.

## `shareable`

What SelixyYap can share: the screens, then the windows, unless
[`portal_picks`], then the cameras. On Windows, SelixyYap's own windows
aren't among them, nor its console's.

## `PICKED`

What [`Source::Screen`] shares: the pick from [`shareable`] in the share
menu, until another. Where [`portal_picks`], the pick may be
[`Source::Screen`] itself, which the system's dialog picks.

## `pick`

Shares `source` from now on where [`Source::Screen`] is asked for.

## `picked`

`source`, with [`Source::Screen`] as what was picked.

## `Control`

What SelixyYap tells a running job.

## `Control::Send`

Send the video to the server Discord started the stream on.

## `Control::Switch`

Share this screen or window in place of the one shared, once it gives
a picture; where [`portal_picks`], what the system's dialog picks. The
stream goes on with the one shared until then, and when the dialog is
cancelled.

## `Control::Hear`

Play a watched stream's sound, or not, as being deafened changes.

## `Control::Volume`

Play a watched stream's or a video's sound this loud.

## `Control::Play`

Play the video, from the start once it has ended.

## `Control::Seek`

Move to this many milliseconds into the video.
