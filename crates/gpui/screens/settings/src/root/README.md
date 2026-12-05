# root

L'entité `Settings`, l'écran principal des réglages utilisateur.

## Qui fait quoi

- `screen.rs` : structure `Settings`, constructeur, section et sous-section choisies, défilement, serveur choisi pour les MP, nombre de lignes affichées des longues listes.
- `follow.rs` : synchronisation avec l'état de la session (`profile_editor`), bascule des sections et `current_sub`, la sous-section que le défilement de la page a atteinte. Fermer l'éditeur de profil ramène à la page Compte.
- `escape.rs` : actions d'échappement et fermeture propre des réglages.
- `view.rs` : implémentation de `Render` : la fenêtre avec sa navigation et sa page ; la section « Modifier les profils » prend tout l'écran avec l'éditeur de profil, comme sur le web.
