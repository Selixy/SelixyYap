# crates/protocol/bridges/src/plugin

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

### `dirs.rs`

The folder a plugin keeps its data in.

### `files.rs`

Writing a plugin's small list files, `0600` in a `0700` folder, with a warning when it fails.

### `ids.rs`

Each messenger's plugin, its program and its folder name.

### `layout.rs`

Whether a plugin is on, and where its program is, as `layout.json` keeps them.

### `mod.rs`

The messengers' plugins: each program's identity, folder and state.
