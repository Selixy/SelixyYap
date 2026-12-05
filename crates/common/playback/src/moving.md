# `moving.rs`

How the model reads Lottie stickers and videos, which this crate decodes;
videos go through the decoding worker (`sandbox`).

## `register_moving_pictures`

Hands the model how to read Lottie stickers and videos, which the core
decodes.

## `decode_lottie`

A Lottie sticker's JSON, decoded as [`decode_picture`] decodes a picture.
Only what [`selixyyap_discord::ready::lottie_sticker`] names comes here:
ThorVG's parser never sees pictures from anyone else.

## `decode_lottie_at`

[`decode_lottie`] for the JSON in `file`.
