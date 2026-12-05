# `backend.rs`

Matrix and voice task ownership shared by native UI adapters.

## `Backend`

Keep this handle for the signed-in client's lifetime, independently of the
selected conversation. Drop it on the client thread to cancel network work.
Explicit logout is a command, so the session is revoked only after voice and
sync have stopped successfully.

## `Backend::send`

Return the command on failure so the application can clear pending state.
