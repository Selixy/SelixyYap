# client

`Client` : l'application et son backend, avec les actions, les événements et les files à vider.

## Qui fait quoi

- `events.rs` : les lectures d'événements et l'envoi d'une action (`server_owner`, `take_events`, `take_saved_accounts`, `dispatch`, `apply`).
- `linking.rs` : le lien d'un compte Discord, par code QR ou par mot de passe (`signing`, une tâche à part pour que le code QR reste affiché) : son avancement, son arrêt et l'exécution des effets, dont `Effect::SavedAccounts`, le travail sur les comptes enregistrés quand aucun n'est connecté, sur une tâche à part dont les évènements ont leur propre file.
- `state.rs` : les constantes, la structure `Client` et ses lectures (`runtime`, `root`, `state`).
- `takes.rs` : les files à vider : liens Discord (`take_linking`, `take_signing`), sons, alertes et image copiée.
- `visible.rs` : les lignes en vue et les images à charger (`visible`, `want_pictures`).

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

### `events.rs`

#### `Client::server_owner`

The owner of the selected room's server, whose member row wears a
crown.

#### `Client::take_events`

The backend's events once it has started; the window receives them
on its executor and hands each to [`Client::apply`].

### `linking.rs`

#### `Client::stopped`

The backend's events ended: it stopped.

#### `Client::link_discord`

Starts linking a Discord account, by QR code or with a pasted token,
in place of any linking under way. The work runs on the backend's
runtime.

### `mod.rs`

The application and its backend: actions go to the application, its
effects to the backend, and the backend's events back to the
application.

### `state.rs`

#### `VISIBLE_MARGIN`

Rows reported beyond each end of those in view, so the core decodes
their previews before they show.

#### `REPORT_EVERY`

The least time between two reports of the rows in view.

#### `Client::linking`

Linking a Discord account, while it runs: dropping it stops it. Its
progress goes to the window once ([`Client::take_linking`]); a stop
is noted for the window to let go of its listener.

#### `Client::sounds`

Sounds the core asked for, for the window to play; new messages to
tell of; a picture to put on the clipboard.

#### `Client::share_typing`

Others see when this account types, as Messages' settings say; off,
the core's typing commands go nowhere.

#### `Client::started`

A backend started since the window last looked, as an account
signing in starts one: the window hands the core what this device
kept for it.

#### `Client::sent`

What the core sent its backend, for the tests to read.

#### `Client::runtime`

The backend's runtime, for what runs beside the window.

#### `Client::root`

The data folder.

### `takes.rs`

#### `Client::take_linking`

Linking's progress, once linking has started; the window hands each
step to [`Client::linking`].

#### `Client::take_sounds`

The sounds the core asked for since this was last asked.

#### `Client::take_alerts`

The new messages to tell of since this was last asked.

#### `Client::take_copied_picture`

The picture to put on the clipboard, since this was last asked.

#### `Client::link_stopped`

Whether linking stopped since this was last asked.

### `visible.rs`

#### `Client::visible`

The rows from `first` to `last` of the open timeline are in view:
report them with a margin, so the backend decodes their previews and
lets go of distant ones, and ask for earlier history once the top is
under [`PREFETCH_ROWS`] rows away (half a page, so the page lands before
the top shows), and newer as near the end of a window of older messages.
`reads` says whether someone reads the newest message: it's in view
and the window is in front.
Returns false when the last report was under [`REPORT_EVERY`] ago;
the window reports again after.

#### `Client::want_pictures`

Avatars and icons the rows show, which the backend downloads and
decodes once; those already here are skipped.
