# crates/selixyyap-discord/src/bin

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

### `selixyyap-discord-probe.rs`

Developer probe for Discord voice, run by hand with a test account.
It is not part of SelixyYap. See docs/discord/README.md#testing.

#### `messages`

Prints the latest page of a text channel as SelixyYap would show it. It reads only.

#### `online`

The first snapshot after connecting, with voice channels this account can join.

#### `Recorder`

Keeps each speaker's audio for the probe to save.

#### `save_recordings`

Write each speaker's audio to a WAV file and summarise it.

#### `beeps`

A short 660 Hz beep at the start of every second, as mono f32, the
microphone's format.

#### `read_hidden`

Read one line from the terminal without echoing it.

### `selixyyap-game-detection-probe.rs`

Measure only the game detector, using a downloaded or custom catalogue.
