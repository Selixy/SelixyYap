# root

L'entité `ServerSettings`, affichée quand l'état du cœur demande les réglages d'un salon ou d'un serveur.

## Qui fait quoi

- `screen.rs` : `ServerSettings`, sa création, et `Local`, ce que seul l'écran retient (liste ouverte, saisies, image choisie).
- `follow.rs` : l'ouverture, la fermeture, le focus, les champs de texte et le rappel des changements non enregistrés.
- `escape.rs` : l'envoi d'une action au cœur et la touche Échap.
- `view.rs` : le rendu : l'écran, puis la liste ouverte.
