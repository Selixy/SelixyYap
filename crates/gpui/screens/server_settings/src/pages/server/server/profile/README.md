# profile

La page « Profil du serveur ».

## Qui fait quoi

- `page.rs` : `profile_page`, le titre, le nom et l'icône, avec la carte d'aperçu à droite.
- `icon.rs` : « Changer l'icône du serveur » et « Supprimer l'icône ».
- `card.rs` : la carte d'aperçu du serveur (bannière, icône, nom, mois de création tiré de l'identifiant du serveur). Les compteurs « en ligne » et « membres » et la bannière choisie du web manquent : le cœur n'a pas ces données.
- `fields.rs` : `profile_fields`, le champ de texte du nom, qui envoie `WriteServerSetting`.
