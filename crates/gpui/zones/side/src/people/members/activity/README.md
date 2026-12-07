# activity

Le panneau « Activité » au-dessus de la liste des membres d'un salon de serveur.

## Qui fait quoi

- `mod.rs` : déclare et réexporte les sous-modules.
- `cards.rs` : `build_cards` filtre `AppState::activity_feed` par `AppState::activity_people` pour le salon affiché, exclut les activités en cours dont l'auteur est hors ligne, et préfère l'image et l'horodatage de la présence quand l'activité est en cours.
- `time.rs` : `subtitle` met en forme l'horodatage relatif (`vient de commencer`, `pendant X min/h/j`, `il y a ...`) ou les agrégats hebdomadaires (`Le plus joué`, `titres cette semaine`).
- `header.rs` : `activity_header` rend « Activité — N », la roue dentée des réglages juste après le titre (elle note sa position dans `GearCorner` pour que le menu s'ouvre sous elle) et le chevron de dépliage au-delà de 3 cartes.
- `card.rs` : `activity_card` rend une carte 70 px cliquable vers le profil du membre.
