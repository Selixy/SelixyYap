# plugin

Ce que le moteur sait des plugins de capacité `messenger`.

- `known.rs` : `register` enregistre comme réseau chaque messagerie décrite dans `<données>/plugins/` ; `dir` et `folder`, le dossier de données de l'une.
- `state.rs` : `programs`, les programmes allumés selon `layout.json`, et `offered`, les mêmes selon des offres déjà lues.
- `files.rs` : les petits fichiers que le moteur garde dans ce dossier.
