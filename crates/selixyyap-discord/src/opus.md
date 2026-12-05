# `opus.rs`

Opus, from the libopus inside SelixyYap's libwebrtc archive, which every SelixyYap
build links already. A second libopus, such as `opus2` builds, would put
the same symbols in the binary twice.

## `Application`

What an encoder is tuned for.

## `Application::Voice`

Speech, as a microphone sends.

## `Application::Audio`

Anything else, such as a shared screen's sound.

## `Encoder`

An Opus encoder at 48 kHz.

## `Encoder::encode_float`

Encodes one frame of interleaved samples into `out`, returning the
packet's length.

## `Decoder`

An Opus decoder at 48 kHz.

## `Decoder::decode`

Decodes a packet into interleaved samples, returning the samples per
channel. `fec` reads the forward error correction a packet carries
for the one before it.

## `Decoder::conceal`

Conceals a lost packet, filling all of `pcm`: a frame's worth of
sound that carries on from the last.
