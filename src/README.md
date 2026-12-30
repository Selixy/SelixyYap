# src

Le binaire `selixyyap`, le seul programme : les commandes qui n'ouvrent pas de fenêtre (`--version`, `--help`, `--smoke-test`, `--audio-devices`, `--release-discord-links`), puis la fenêtre GPUI de `crates/gpui/app` pour tout le reste.

## Qui fait quoi

- `main.rs` : choisit entre une commande et la fenêtre ; le processus de diffusion et le réglage mémoire passent d'abord.
- `build_info.rs` : donne à `selixyyap-desktop-update` la version, le canal et le commit que `build.rs` a relevés.
- `translations.rs` : les fichiers de `translations/`, intégrés au programme pour que chaque paquet ait ses textes.
- `LICENSE-emojibase.txt` : la licence des noms d'émojis, copiée dans les paquets par `scripts/release_package.py`.

## Pourquoi

La logique du système vit dans `crates/common/desktop/`, que la fenêtre GPUI lit aussi.
