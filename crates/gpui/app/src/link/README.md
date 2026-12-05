# link

Le démarrage et le lien avec le cœur.

## Qui fait quoi

- `arguments.rs` : `Arguments`, `[--preview] [--data-dir <dossier>] [--background] [LIEN]`, le
  lien étant un lien Discord, seul ou après `--open-link`.
- `folder.rs` : le dossier de l'aperçu et la prise du dossier de données.
- `register.rs` : ce que chaque démarrage hors aperçu inscrit auprès du système : l'entrée de menu (Linux), le gestionnaire des liens Discord et le démarrage à la connexion.
- `start.rs` : `start`, qui rend le client prêt et l'`Instance` à garder, ou rien quand le dossier
  est déjà tenu.

## Les démarrages

- Sans `--preview` : le dossier de `--data-dir`, sinon le dossier de données habituel. Il est pris
  d'abord ; tenu par un autre SelixyYap, ce démarrage lui est passé (sa fenêtre revient, avec le
  lien), et le programme s'arrête sans rien ouvrir. Puis les inscriptions au système (`register.rs`), les fichiers Discord, et la
  session enregistrée (`Action::Restore` si `chat::can_restore`). `--background` ne vaut qu'avec
  une session enregistrée et sans lien.
- Avec `--preview` : le dossier de `--data-dir`, sinon un dossier temporaire ; l'aperçu local, sans
  prise du dossier ni préparatifs, sans lien ni arrière-plan.
