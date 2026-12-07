# preview

L'aperçu de la page Accessibilité : le titre « Aperçu » et la boîte de conversation du kit
(`ChatPreview`), remplie comme sur le client web.

## Qui fait quoi

- `mod.rs` : déclare les fichiers et réexporte `accessibility_preview`.
- `sample.rs` : `accessibility_preview` : l'heure actuelle (à l'horloge choisie), les textes du web,
  les émojis 🥀 et 🪤 des deux réactions (les images `/assets/72c408f051b42abe.svg` et
  `/assets/ca3c325c4602f019.svg` du web), compteurs 3 et 1.
- `people.rs` : le nom d'affichage du compte avec son style de nom et son effet (`AppState::account_style`, le même que la carte du compte), son avatar
  avec sa décoration, et la pile de droite : les avatars par défaut 2, 3 et 4 de Discord
  (`default_avatar`, identiques octet pour octet aux images du web) avec les statuts absent, ne pas
  déranger et en ligne.

## Pourquoi

La page le donne au cadre (`page_pinned`), qui le garde collé en haut pendant le défilement,
comme l'élément `sticky` du client web. Le web montre « en ligne sur mobile » pour le troisième
avatar ; `Status` du kit de personnes n'a pas cette forme, l'aperçu montre la pastille en ligne.
