# card

La carte du profil que le cœur montre : un popout près du clic, ou une modale pour le profil complet. Échap et
un clic dehors envoient `CloseProfile`.

## Qui fait quoi

- `person.rs` : `PersonCard`, sa place à l'écran, le clavier, et `ShowProfile` à chaque `ChatEvent::Person`.
- `view.rs` : le popout, la modale et leur contenu ; la carte du compte (`account`) se pose au-dessus du panneau de compte.
- `face/` : la fiche elle-même (fond, bannière, identité, bio, rôles, bas de fiche).
- `tabs/` : le volet de droite de la fiche complète.
