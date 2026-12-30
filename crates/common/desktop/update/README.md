# selixyyap-desktop-update

Les mises à jour du programme et l'identité de sa version, partagées par toute fenêtre.

## Qui fait quoi

- `src/lib.rs` : la liste des versions publiées, le choix de la version à proposer et la détection de la façon dont le programme est installé.
- `src/install/` : le téléchargement et la vérification des sommes, puis, à la demande, le remplacement du programme (AppImage ou installeur) et sa relance.
- `src/signature.rs` : la vérification des signatures minisign avec les clés de `packaging/keys/`.
- `src/build_info.rs` : la version, le canal et le commit du programme, que le binaire racine renseigne avec ce que `build.rs` lui passe.

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais) : `build_info.md`, `install/README.md`, `lib.md`, `signature.md` dans `src/`.
