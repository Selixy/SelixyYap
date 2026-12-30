# `session.rs`

Restoring the session and signing out.

## `Application::backend_failed`

Call when the backend could not accept an effect's command.

## `Application::stop_waiting`

Ends what dialogs wait for once no answer can come: sending a friend
request, saving the custom status and fetching a profile fail.

## `Application::stopped`

Call after the event stream closes. Error details from the last event survive.

## `Application::reset`

Forgets the signed-out account's state; drafts stay, as Discord's client
keeps its `DraftStore` when it signs out.
