# `discord_video.rs`

Camera video in Discord calls, over the call's own voice connection.
SelixyYap encodes its camera in H264 on the camera's thread and hands each
frame to the call. Everyone else's camera arrives as whole frames, which
one thread decodes into a feed made at the size its tile shows. A camera
whose tile is out of sight isn't asked for, and its decoder goes.

## `BITRATE`

The camera's bitrate, in kbit/s: about what Discord's clients send 720p
at.

## `PRUNE`

How often the decoding thread lets go of decoders for tiles gone from
sight.

## `LADDER`

Discord's ladder of camera qualities, as its clients work it out from a
budget of 1280×720 pixels: each value asked for, and the pixels a
sender asked for it films at. Its bitrate follows the pixels, 2.5 Mbit/s
at 100 down to 264 kbit/s at 50 (416×234).

## `BUDGET`

The pixels all the cameras asked for share.

## `Filming`

This account's camera, filming into the call until dropped or stopped.

## `Filming::feed`

What the self-view shows.

## `Filming::started`

The capture clock's start, the same across cameras.

## `Filming::start`

Sends a camera to the call, once [`Self::open`] has opened one.

## `Filming::open`

Opens the camera `id`, or the first, off the call's loop, once the
one filming has closed: one camera at a time. It films into the call
as soon as it opens, and resolves with its first picture, for
[`Self::opened`].

## `Filming::opened`

Keeps the camera [`Self::open`] opened.

## `Filming::stop`

Closes the camera, and tells the call it stopped.

## `Filming::sink`

Where a camera's pictures go: mirrored into the feed, and encoded
into the call.

## `Watching`

Everyone else's cameras, by Discord user id: a feed for each who films,
and what's been asked of the call for them.

## `Watching::shown`

Told when any of their tiles comes into sight, goes, or changes size.

## `Watching::start`

Decodes the call's camera frames on a thread of their own, until the
call ends.

## `Watching::film`

Keeps a feed for each of `filming`, and lets go of the others'.

## `Watching::feed`

The feed of `user`'s camera, while they film.

## `Watching::ask`

Asks the call for each camera in sight as Discord's desktop app
does, with `others` in the call besides this account, and for none
out of sight, when that changed.

## `wants`

The quality and pixels asked for each camera in sight: by its tile's
size in physical pixels, which the UI gives at the window's scale,
whichever way the camera's frames come. A phone's picture, turned
upright, shows narrower than its tile, so the tile's pixels are at least
what it shows at, never the smaller count of a picture on its side.

## `quality`

The quality Discord's desktop app asks for a camera when `cameras` film
and `others` are in the call: the tile in focus at 100; in a call with
one other, the step that fills its tile of `pixels`; and otherwise the
largest step all the cameras fit in the budget at.

## `step`

The ladder's step for a tile of `pixels`, or of any size for 0: the
first larger than the tile, or failing one, the largest at which all of
`cameras` fit in the budget. Discord's clients look at the tile first,
so it can go one step past that.

## `decode`

Decodes each camera's frames into its feed, at the size it shows. A
camera gets a decoder when its tile is in sight, from a keyframe, and
loses it when the tile goes.

## `tests::cameras_are_asked_for_as_discords_desktop_app_asks`

A group call: by how many film, whatever the tile.

## `tests::a_turned_camera_is_asked_for_by_its_tile`

A phone's camera, turned upright in its tile, is asked for by the
whole tile in physical pixels, as a camera filming the right way up.
