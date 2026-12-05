# themes

Les carrés de thèmes de la page Apparence et ce que chaque choix fait.

## Qui fait quoi

- `tiles.rs` : le carré de 48 px d'un thème (`theme_swatch`, avec sa coche de sélection et son cadenas), la grille et le sous-titre gras de section (`sub_heading`, 16 px, graisse 600).
- `standard.rs` : les thèmes par défaut de Discord, Clair en premier.
- `nitro.rs` : le bouton « Aperçu du thème », la carte Nitro et les thèmes de couleur : verrou selon `client_themes_locked()` (un clic sur un dégradé verrouillé le montre sans le garder), thème de campagne Vice City. Chaque dégradé est peint avec `gradient_layers` du kit.
- `choose.rs` : `choose_theme`, qui choisit un thème local (aussi appelé par la fenêtre pour suivre le compte), et les actions des carrés : garder un thème client sur le compte, le montrer sans le garder.
