# selixyyap-desktop-update

Les mises à jour du programme et l'identité de sa version, partagées par toute fenêtre.

## Qui fait quoi

- `src/lib.rs` : la liste des versions publiées, le choix de la version à proposer et la détection de la façon dont le programme est installé.
- `src/install.rs` : le téléchargement, la vérification des sommes et le remplacement du programme (AppImage ou installeur).
- `src/signature.rs` : la vérification des signatures minisign avec les clés de `packaging/keys/`.
- `src/build_info.rs` : la version, le canal et le commit du programme, que le binaire racine renseigne avec ce que `build.rs` lui passe.

## Pourquoi

Aucune fenêtre n'affiche encore les mises à jour pour l'instant : le code reste ici, testé, pour que la fenêtre GPUI s'en serve.

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais) : `build_info.md`, `install.md`, `lib.md`, `signature.md` dans `src/`.
