# claim

La prise du dossier de données.

## Qui fait quoi

- `types.rs` : `Start`, `Refused`, `Launch` et `Instance`.
- `claim.rs` : `claim` passe la main à l'instance déjà ouverte, `claim_only` refuse quand le dossier est tenu.
- `hand.rs` : le jeton d'activation du démarrage et la demande à l'instance déjà ouverte.
- `tests.rs` : les tests.

## Notes des fichiers

One SelixyYap for each data folder, unless Settings → Advanced allows more:
starting it again brings the running one's window forward and ends. The
first start makes the folder `0700` (and sets an existing one back to it,
[`private::folder`]), holds `instance.lock` (`0600`) in it, which the system lets go
of when the process ends, and listens for later starts: on a Unix socket
beside the lock, which carries the desktop's activation token, or on
Windows a named event. See docs/tray.md.

### `types.rs`

#### `Start`

What this start of SelixyYap goes on to do.

#### `Start::Run`

Run, as the first on the folder or one more beside it.

#### `Start::Handed`

Another SelixyYap runs on the folder and was asked to show its window,
unless this start was for the tray only: nothing is left to do.

#### `Refused`

Why `claim_only` didn't take the folder: another process holds it, or the
system couldn't tell.

#### `Launch`

What a later start asks the running SelixyYap to show: the desktop's
activation token, and a Discord link when the desktop handed it one.

#### `Instance`

A running SelixyYap's hold on its folder, while it's the first there.

#### `Instance::listen`

Calls `opened` on a thread of its own for each later start that asks
for the window, with the activation token the desktop gave that start.

### `claim.rs`

#### `claim`

Starts SelixyYap on `root`. With another running there and `alone`, hands
this start to it, which shows its window unless `background`.

#### `claim_only`

Takes the folder and listens for later starts, or refuses. It asks nothing
of a running SelixyYap, and writes nothing beyond the lock file.

### `hand.rs`

#### `PATIENCE`

How long a later start keeps trying to reach the first, which may still
be starting, or restarting with another renderer.

#### `activation_token`

The token the desktop launched this start with, which lets the window
shown take the focus: Wayland's xdg-activation or X11's startup
notification.

#### `hand`

Asks the first SelixyYap to show its window, waiting a little for it to listen.
