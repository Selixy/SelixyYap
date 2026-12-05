# crates/common/client/src

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

### `browser.rs`

Opens web pages in the browser people chose; so far only Discord's
captcha while linking. On the private test display, and in tests, no
page opens: the host's browser would show it.

#### `open`

Opens `page` in the default browser, and logs why if it couldn't.

#### `xdg_open`

Starts `xdg-open` without `LD_LIBRARY_PATH`: the libraries SelixyYap was
started to find, as from its development shell or a Nix wrapper, are
other versions than the browser's, and Firefox exits at once on them.
A thread waits for `xdg-open`, so a failure shows in the log.

### `lib.rs`

Le lien entre une fenêtre et le cœur, sans dépendre d'une boîte à outils d'interface.
