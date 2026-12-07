# import

- `mod.rs` : `import` met le plugin d'un ZIP dans `<données>/plugins/<id>/`.
- `program.rs` : un fichier de description accompagné de son programme ; son dossier devient la racine copiée.
- `unpack.rs` : copie ce dossier (programme, bibliothèques, `lang/`), 512 Mio par fichier et 2 Gio en tout, et pose le droit d'exécution.
- `error.rs` : `ImportError`, que la fenêtre traduit.

Un nom qui sort du dossier (`..`, chemin absolu) est ignoré (`enclosed_name`).
