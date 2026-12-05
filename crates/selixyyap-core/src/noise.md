# `noise.rs`

Noise suppression for Discord voice's microphone, and the voice gate's
sensitivity. DeepFilterNet 3 takes out noise by default, keyboard clicks
included; RNNoise stays available to compare. Both work on 10 ms blocks at
48 kHz, as the microphone does, two at a time: a call sends 20 ms.

## `Suppressor`

Which network takes out the microphone's noise.

## `Suppressor::Off`

Leaves the noise in; RNNoise still tells the gate which blocks are
speech.

## `Strength`

How far the suppressor turns noise down. Less leaves some of the room in,
which can sound more natural. Below 20 dB, DeepFilterNet's leftover typing
got past the voice gate's level: at 12 dB the gate sent 81-86% of pauses
with typing, rather than 6.4% at full strength.

## `Strength::Full`

Takes out all the noise it can, and with it high-pitched giggles and
breathy laughs, which DeepFilterNet takes for noise.

## `Strength::Medium`

Sends about half of such a laugh, and as little typing in pauses as
Full does.

## `Strength::limit`

The attenuation limit, in dB.

## `FULL`

An attenuation limit of this many dB or more takes out all the noise the
network can.

## `DEFAULT_SENSITIVITY`

The quietest speech the voice gate sends unless changed, in RMS dBFS after
processing.

## `set`

Chooses the suppressor for every call; a call going on switches at its
next block.

## `set_strength`

Sets how far every call's suppressor turns noise down; a call going on
takes it at its next block.

## `set_limit`

Limits how far the suppressor turns noise down, in dB, by mixing some of
the microphone back in.

## `set_sensitivity`

Sets the quietest speech the voice gate sends in every call, in RMS dBFS
after processing; a call going on takes it at its next block.

## `set_dereverb`

Takes a room's late reverb out of every call's microphone, before the
noise; a call going on takes it at its next block.

## `set_declick`

Takes what DeepFilterNet leaves of clicks out of every call's microphone,
as [`crate::declick`] does; on unless this says otherwise. A call going on
takes it at its next block.

## `denoise::BLOCK`

10 ms at 48 kHz: both networks' frame.

## `denoise::PAIR`

Blocks the denoiser takes at once: a call's 20 ms frame. DeepFilterNet
runs its networks once for both, which took its time per 10 ms from
188 us to 143 us. A call sends only whole frames, so the first block
waited for the second anyway.

## `denoise::FULL_SCALE`

Samples come in 16-bit range, as WebRTC processes them; DeepFilterNet
works in full scale.

## `denoise::SPEECH_SNR`

DeepFilterNet's estimate of a block's speech-to-noise ratio, in dB,
from which the block counts as speech. It runs from -15 for silence to
35. Lower, keyboards opened the gate in pauses; higher, quiet speech
sometimes didn't.

## `denoise::NOISE_ONLY`

DeepFilterNet's speech-to-noise estimate below which a block is only
noise, in dB, and how many such blocks in a row make a pause. In a
pause, while the voice gate decides what's sent, its two decoders, two
thirds of its work, don't run and the block's gains are zero, until a
block isn't noise. 500 ms is past the
voice gate's hold, so what the gate sends after speech is processed in
full. Skipping them from the first such block took the wideband PESQ
of what the gate sent over hiss from 3.00 to 2.62.

## `denoise::GAINS_UP_TO`

The highest speech-to-noise estimate, in dB, at which DeepFilterNet
still runs both its stages, the top of its range.

## `denoise::SPEECH_PROBABILITY`

RNNoise's probability from which a block counts as speech.

## `denoise::Denoiser`

Takes out a microphone's noise, a pair of blocks at a time, and tells
which blocks are speech.

## `denoise::Denoiser::limit`

The attenuation limit in dB, and the share of the microphone it
mixes back in.

Limits how far noise is turned down, in dB; [`super::FULL`] or
more takes out all it can. libDF mixes the microphone back into
its spectrum; RNNoise's output gets the same mix of the block it
lines up with.

## `denoise::Denoiser::noisy`

A pair's samples, in full scale, before and after DeepFilterNet;
RNNoise uses a block of `noisy`.

## `denoise::Denoiser::previous`

RNNoise's output is a block behind: the input it lines up with.

## `denoise::Denoiser::declicker`

Takes clicks out of DeepFilterNet's output while asked to.

## `denoise::Denoiser::noise`

How many blocks in a row DeepFilterNet took for noise alone.

## `denoise::Sent`

What becomes of the blocks the denoiser puts out.

## `denoise::Sent::Gated`

The voice gate decides from their speech estimate, so in a pause
DeepFilterNet runs only its encoder, unless a block of the pair
isn't noise.

## `denoise::Sent::Always`

They're sent, pauses too, as while push-to-talk's key is down.

## `denoise::Sent::Never`

They aren't, as while the key is up: DeepFilterNet runs only its
encoder, which keeps its state and its speech estimate going, and
puts out the strength's mix of the microphone.

## `denoise::DEEP_FILTER_NET_LAG`

How far DeepFilterNet's output is behind its input, in samples.

## `denoise::Network::Off`

RNNoise only hears speech; the block goes out as it came.

## `denoise::Denoiser::new`

DeepFilterNet takes about 60 ms to load. If it doesn't, RNNoise
stands in.

## `denoise::Denoiser::suppressor`

The suppressor asked for, whichever stands in.
