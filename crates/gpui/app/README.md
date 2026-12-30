# selixyyap-gpui

La bibliothèque de la fenêtre GPUI, que le binaire racine `selixyyap` lance (`selixyyap_gpui::run`), et `selixyyap-gpui`, un binaire mince au-dessus.

## Qui fait quoi

- `src/lib.rs` : `run`, le journal, les arguments puis le démarrage.
- `src/main.rs` : le binaire `selixyyap-gpui`, qui règle la mémoire, laisse passer le processus de diffusion et appelle `run`.
- `src/link/` : les arguments, le dossier de données et le client.
- `src/window/` : la fenêtre, la connexion et les zones.
- `src/system/` : l'intégration au système.

## Lancer

- `selixyyap` (ou `selixyyap-gpui`) : le compte de la personne, sur le dossier de données habituel. Un seul SelixyYap
  par dossier de données.
- `selixyyap --preview` : l'aperçu local, sans compte ni réseau, sans rien toucher au système.
- `--background` : démarre dans la barre système avec une session enregistrée.
- `LIEN` (`discord://…` ou `https://discord.com/…`, seul ou après `--open-link`) : l'ouvre ; un
  SelixyYap déjà ouvert sur le dossier le reçoit.
- `--data-dir <dossier>` : un autre dossier de données.

## Les messageries

Le cœur démarre les programmes compagnons (`selixyyap-whatsapp`, `selixyyap-messenger`,
`selixyyap-instagram`, `selixyyap-linkedin`) des messageries activées dans `layout.json` (`plugins`)
et liées sur le dossier de données. Chacun est pris au chemin gardé dans `layout.json`, sinon à celui
de `SELIXYYAP_SIDECAR`, sinon à côté du binaire, sinon dans le `PATH`. La feature `bridges` de
`selixyyap-core` les branche.

## Les traductions

Elles se lisent dans le dossier de `SELIXYYAP_LANG`, sinon dans `lang/` à côté du binaire, sinon dans
`translations/` du dépôt qui l'a compilé, sinon dans les textes intégrés au programme.

## Au repos

La fenêtre s'ouvre avec `idle_sleep` : sans le focus, elle dort tant que rien n'est à
dessiner (voir `vendor/gpui/README.selixyyap.md`).
