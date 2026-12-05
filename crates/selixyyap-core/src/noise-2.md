# `noise.rs` (2)

## `denoise::Denoiser::pair`

Takes the noise out of two 10 ms blocks of mono, in 16-bit range,
in place, and returns whether each is speech. DeepFilterNet's
output is 30 ms behind its input, 31 with the declicker, RNNoise's
10 ms. `sent` holds for both blocks.

`lightly`, DeepFilterNet runs only its encoder, a third of its
work, which keeps its state and its speech estimate going, and
the blocks pass as they came, at the same delay: for catching up
when the microphone falls behind. RNNoise is cheap enough to run
in full.

## `denoise::deep_filter_net`

DeepFilterNet 3 with both its stages on every block outside a pause
([`PAUSE`]), as libDF's own command line runs them on every block. The
library's defaults skip deep filtering above
20 dB SNR and gains above 30, which dulled clean speech (PESQ 3.91
rather than 4.53) and took up to 5 dB off speech over a fan.

## `tests::turned_down`

What's left of 2 s of steady noise after a denoiser, in dB below it.

## `tests::deep_filter_net_run_lightly_passes_the_block_at_its_delay`

Run lightly, as when the microphone falls behind, DeepFilterNet
passes the microphone through as it came, as late as its own output,
so switching between the two doesn't jump.

## `tests::deep_filter_net_takes_a_pair_as_it_takes_one_block_at_a_time`

libDF's networks run once for a pair of blocks, and each block comes
out as it does from networks run once for each.

A voice-like tone, on for half a second at a time.

## `tests::compares_suppressors`

Runs a recording through both suppressors alone, without the rest of
the microphone's processing: raw mono f32 48 kHz in full scale from
`SELIXYYAP_NOISE_IN`, written to `SELIXYYAP_NOISE_OUT` + `deepfilternet.f32` and
`rnnoise.f32`, with a CSV beside each of every block's microseconds
(half its pair's),
DeepFilterNet's SNR estimate and RNNoise's speech probability. It
prints how long DeepFilterNet took to load and the memory it took.
`SELIXYYAP_NOISE_LIMIT` limits the attenuation, in dB.
