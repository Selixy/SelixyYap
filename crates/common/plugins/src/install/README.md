# install

- `locate.rs` : `find` cherche le programme à côté de son fichier de description, nulle part ailleurs. Rien n'est téléchargé ni compilé.

  `data_folder` est le dossier donné au plugin, `plugins/<id>/` ; quand le programme lui-même est posé à ce chemin (à plat dans `plugins/`), c'est `plugins/<id>.data/`. L'indication « introuvable » désigne donc `plugins/<id>/<programme>`.
- `import/` : installer un plugin depuis un ZIP choisi par la personne.
