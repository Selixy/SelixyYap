# `retry.rs`

Files that failed to download while the messenger was not connected try
again once it is.

## `Bridges::retry_media`

The messenger of `network` is connected: the open conversation's
failed downloads, if it is that messenger's, go back to waiting.
