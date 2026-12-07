# learn

La page plein écran des boosts, ouverte par « En savoir plus » du bandeau des autocollants.

## Qui fait quoi

- `screen.rs` : `learn_page`, le fond, le défilement et la croix (Échap ferme aussi).
- `top/` : l'identité du serveur, le grand titre, « Booster ce serveur » et la vidéo.
- `tiers/` : les trois cartes de niveau.
- `more/` : le tableau comparatif, la section communauté et la FAQ.

## Pourquoi

- La barre flottante du bas reprend « Booster ce serveur » au défilement (`top/float.rs`).
- La section « autres avantages » du web manque : les noms et descriptions de ses cartes ne sont
  pas dans les fichiers de langue de Discord, et le cœur ne lit pas ce catalogue.
- La page ne s'ouvre que depuis un serveur sans boost : elle dit donc « Pas de boost ».
- « Offrir Nitro » n'est pas dessiné : le cœur n'a pas d'achat de cadeau.
- « Booster ce serveur » ouvre la page des boosts dans le navigateur.
- La vidéo ne se lit pas dans la fenêtre : un clic l'ouvre dans le navigateur.
- L'affiche de la vidéo et les gemmes des niveaux sont des images de Discord, récupérées par
  `scripts/fetch-logos` ; sans elles, un fond uni et des ronds vides.
