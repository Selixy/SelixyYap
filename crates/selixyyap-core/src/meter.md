# `meter.rs`

The input level meter. It reads the chosen microphone on this machine, raw
and before any processing, and never involves a call: it works while muted,
outside calls and in the preview.

## `InputMeter`

Measures one microphone until dropped.

## `Shared::level`

0 to 1 over the last 60 dB, as f32 bits.

## `AVAILABLE`

Whether this platform can show the level.

## `InputMeter::start`

Starts measuring `microphone`, a device id from [`crate::voice::State`],
or the system default for `None`.
Tests (`test-fixtures`) open no device: the level stays at 0.

## `InputMeter::failed`

The microphone could not be opened or stopped delivering sound.

## `RATE`

16 kHz mono is plenty for a level, and 20 ms reads keep it lively.

## `meter_level`

Maps an RMS amplitude to the meter's 0 to 1 over the last 60 dB.
