# tabs

Le volet de droite de la fiche complète : les onglets Activité, Liste de souhaits, amis en commun et
serveurs en commun.

## Qui fait quoi

- `mod.rs` : `tabs` (la barre d'onglets et l'onglet montré) et `Pane`, l'onglet choisi.
- `lists.rs` : les amis et les serveurs en commun, une ligne chacun.
- `stuff.rs` : l'activité récente et la liste de souhaits.

## Comment

- Choisir Activité ou Liste de souhaits envoie `OpenProfileTab`, qui charge les données de l'onglet.
