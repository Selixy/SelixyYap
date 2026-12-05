# `discord_audio.rs` (2)

## `GateMeter::sending`

Whether the gate would be open, sending the microphone.

## `GateMeter::failed`

The microphone could not be opened or stopped delivering sound.

## `GateMeter::playback_failed`

The speakers playing the microphone back couldn't open, or
stopped.

## `QUEUE`

Frames waiting for the speakers; more than this and new ones are dropped.

## `SPEAKER_QUEUE`

What the speakers keep queued: three frames.

## `ECHO_DELAY_MS`

Roughly how late the microphone hears what the speakers played.

## `BLOCK`

Capture works in WebRTC's 10 ms blocks, which are the suppressors'
frames too.

## `BLOCK_TIME`

How long a block of the microphone lasts.

## `BEHIND`

The microphone has fallen behind once this much waits to be processed:
past what a device's larger packets or a thread waking late leave.

## `Pace`

Keeps the microphone's processing up with the microphone. Each block
should take no longer than the 10 ms it lasts; when a busy machine holds
the thread up, audio waits in the microphone's buffer, and once
[`BEHIND`] waits, the suppressor runs lightly until it's caught up.
Waiting longer, the buffer overflows and the call has nothing to send,
which others hear as a robotic voice; a few blocks passed with their
noise matter less.

## `Pace::waiting`

About how much waits in the microphone's buffer.

## `Pace::times`

Times it fell behind, blocks run lightly in all, and the most that
waited since it last fell behind, for the log.

## `Pace::note`

Takes how long a block's read waited and how long its processing
took, and says whether the next block runs lightly. A read that waits
found the buffer empty; one that doesn't took what had waited, and
meanwhile the microphone went on.

## `speakers`

Opens the speakers and returns them with the queue that feeds them.
Every played frame also goes to `reverse` for echo cancellation.

## `Processing`

The microphone's processing, block by block: WebRTC cancels echo and
filters out rumble, the chosen suppressor takes out noise and hears
speech, WebRTC controls the gain of what's left, and SelixyYap levels it and
sets its volume. The gate decides what's sent.

## `Processing::dereverb`

Takes out the room's reverb while asked to.

## `Processing::talk`

Sends instead of the gate in push-to-talk.

## `Processing::preview`

A local microphone test is audible without a transmit key.

## `Processing::level`

The last block's level as the gate heard it, in RMS dBFS.

## `Processing::sent`

The blocks a pair sends, and how many of them each block of the pair
sent.

## `Processing::new`

Takes up `denoiser` if it's the suppressor chosen.

## `Processing::played`

Notes what the speakers played, for echo cancellation.

## `Processing::hear`

Cancels the echo in 10 ms of mono microphone, in place, as it's
read, between what the speakers played before and after it.

## `Processing::pair`

Processes two blocks of mono microphone that [`Self::hear`] took, in
place, and returns the blocks to send, as f32 in full scale: none
while the gate is shut, or in push-to-talk while the key is up. Push
to talk and push to mute go by the key as the pair comes, and send
both blocks or neither, so what's sent starts and ends with a whole
pair, as the call's 20 ms frames do. `lightly`, the suppressor does
only what it must, to catch up ([`Pace`]).

## `measure`

Runs the microphone through a call's processing for [`GateMeter`]
until it stops. The level falls 90 dB a second, as the input menu's
does, and rises at once.

## `capture`

Opens the microphone on `thread` and sends its processed audio while
someone talks: the track plays while the gate is open and pauses
otherwise, so Discord shows speaking only during speech.

## `CaptureRequest::run`

Captures until stopped, with `denoiser` if it's the suppressor
chosen, and returns the one it used, or `denoiser` if the microphone
didn't open.

## `processes_a_recording`

Runs a recording through the microphone's processing: raw mono 16-bit
48 kHz from `SELIXYYAP_AUDIO_IN`, written processed to `SELIXYYAP_AUDIO_OUT`, and
what was sent to `SELIXYYAP_AUDIO_SENT`, with silence where the gate was
closed. `SELIXYYAP_SUPPRESSOR` chooses the suppressor (`rnnoise`, `off`), and
`SELIXYYAP_NOISE_LIMIT` limits its attenuation, in dB. `SELIXYYAP_AUDIO_FAR`, raw
mono 16-bit 48 kHz as long as the input, is what the speakers played,
for echo cancellation, given a 20 ms stereo frame at a time as a call
gives it; then `SELIXYYAP_AUDIO_ECHOED` gets the microphone with only echo
cancelled. `SELIXYYAP_LEVELING=off` turns off evening out the voice.
`SELIXYYAP_PUSH_TO_TALK`, a byte for each block, not 0 while the key is
down, puts the microphone in push-to-talk.

## `open_microphone`

Opens the microphone, mono in 10 ms blocks, to open again if it goes
away and comes back.
