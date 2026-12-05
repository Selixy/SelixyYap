# `media.rs`

Files of the open conversation's messages: downloaded through the
sidecar into a private cache, decoded for the timeline, and saved on
request.

## `cache_path`

The cache's file for an attachment of `network`: a hash of its id, so that no
name from outside reaches the file system, in the messenger's plugin folder.

## `Bridges::fetch_media`

Downloads the attachments `items` (message item, index) of the open
conversation `room` that aren't downloaded or on their way.

## `Bridges::show_again`

Shows the open conversation again, after its files or people changed.

## `Bridges::save_media`

Saves a message's attachment where the person said: from the cache
when it is there, else straight from the messenger.
