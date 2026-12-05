# `call_details.rs`

The call's connection in words and lines, as the voice details popout
shows it: the pings, the loss, the graph's steps, the privacy code's
groups and how a shared screen goes out. No toolkit in it.

## `GRAPH`

The graph's box, and the pings it spans: five minutes of them, as the
call keeps.

## `milliseconds`

A ping as people read it: "42 ms".

## `loss`

The share of packets lost, as "1.2%".

## `Step`

One step of the graph in [`GRAPH`]'s box: from `x0` to `x1` at `y`.

## `graph`

The pings as steps, the newest at the right edge, and the ping at the
top: the smallest 1, 2 or 5 times a power of ten above them all. Each
ping holds for the step before it, so even one shows.

## `groups`

A privacy code in the groups of five digits it's read in.

## `encoder`

Where the stream's encoder runs, by its name: "h264_nvenc" is NVENC on
the GPU, "h264_amf" AMD's AMF, "hevc_vaapi (renderD128, radeonsi)"
VA-API through Mesa's radeonsi driver, "x264" on the CPU.

## `rate`

A bitrate as people read it: "3.8 Mbit/s", or "800 kbit/s" below one.

## `picture`

The stream's size and frame rate: "1920×1080 at 60 fps".
