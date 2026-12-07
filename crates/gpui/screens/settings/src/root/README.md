# root

L'entité `Settings`, l'écran principal des réglages utilisateur.

## Qui fait quoi

- `screen.rs` : structure `Settings`, constructeur, section et sous-section choisies (`go_to` pose la section en haut, ou sous l'élément collant), défilement, serveur choisi pour les MP, nombre de lignes affichées des longues listes.
- `follow/` : synchronisation avec l'état de la session et le défilement.
- `escape.rs` : actions d'échappement et fermeture propre des réglages ; Échap ferme d'abord la boîte de Déconnexion si elle est ouverte (`logging_out`), puis les réglages.
- `view.rs` : implémentation de `Render` : la fenêtre avec sa navigation et sa page ; la section « Modifier les profils » prend tout l'écran avec l'éditeur de profil, comme sur le web. La boîte de Déconnexion se pose par-dessus quand `logging_out` est vrai.
