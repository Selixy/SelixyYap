# crates/common/runtime/src

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

### `lib.rs`

#### `BackgroundRuntime`

Shared network workers, separate from the client's UI executor.

#### `BackgroundRuntime::spawn_blocking`

Runs blocking work, such as a platform call, on Tokio's blocking pool.

#### `BackgroundTask`

Dropping a task handle cancels its Tokio work.
