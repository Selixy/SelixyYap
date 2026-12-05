# `sidecar.rs`

The sidecar process: started with its stdin and stdout piped, one thread
reading its lines, one writing ours. Nothing polls; the threads sleep in
blocking reads and the process ends when its stdin closes.

## `GRACE`

How long the sidecar has to leave after `shutdown` before it is killed.

## `Incoming`

What the reading thread hands over.

## `Incoming::Closed`

The messenger's program closed its stdout: it exited or crashed.

## `Sidecar::ids`

The ids of every program's requests come from one counter, so a reply
names its request whichever program sent it.

## `locate`

Where a messenger's program is: `SELIXYYAP_SIDECAR` when set (tests, a
development build), then beside SelixyYap's own binary, then the `PATH`.

## `Sidecar::request`

Sends a request and returns the `id` its reply will carry.

## `Sidecar::stop`

Asks it to leave, and kills it if it hasn't within a few seconds.
