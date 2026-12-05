# `game_detection.rs`

Lightweight game detection on Linux, Windows and macOS. Only executable
identity is refreshed; no CPU, memory, I/O, environment or thread metrics.

## `interval`

How often the running processes are looked at: every 15 seconds, or
every half second against the test server, where detection runs only
for tests that ask for it, so they don't wait out the scans.

## `Detector::seen`

How many processes the last scan saw.

## `Measurement`

A standalone diagnostic used to measure real scans, without a Discord
connection, CPU sampling, background sleeps or printing the process list.

## `Measurement::heap_before_kib`

The heap in use before the catalogue loads and after the scans, as
glibc counts it.
