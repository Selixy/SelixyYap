# `clip.rs`

Favourite GIFs' thumbnails: an animation encoded as VP9 at a constant
quality, through native/clip.c and the libvpx inside libwebrtc, in a WebM
file of its own. SelixyYap plays it as any video, at a fraction of a GIF's size
and decoding work: a tenth of a WebP's size, measured on Tenor's GIFs.

## `QUALITY`

libvpx's constant quality level: 0 best, 63 smallest.

## `BACKGROUND`

What shows through a transparent GIF, which VP9 can't keep: the panel's
tone.

## `Clip`

The encoder, freed when dropped.

## `Encoded`

An encoded frame, shown from `time`, in milliseconds.

## `thumbnail`

`picture`'s animation as a WebM file at the picture's size, every frame
shown as long as it was; none for a still picture, or when encoding fails.

## `flatten`

Puts transparent pixels over [`BACKGROUND`].

## `CLUSTER_MS`

A block's time is 16 bits from its cluster's, so a cluster spans less.

## `webm`

A WebM file of VP9 `frames`, each shown from its time until the next's
and the last until `duration`, in milliseconds. Each element's size is
worked out before it's written, so the frames are copied once.

## `length_size`

How many bytes a size takes: 7 bits of each, the all-ones value of each
length meaning unknown.

## `head`

An element's id and size, before its contents.

## `tests::gif`

A GIF of `delays.len()` frames, each a shade of red.
