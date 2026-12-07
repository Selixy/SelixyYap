# assets

Les fichiers que les crates embarquent ou que les paquets recopient, sans code.

## Qui fait quoi

- `animations/` : `connecting.webp`, l'animation de l'écran de connexion du client web de Discord (sa vidéo sombre `7ba7fcf2c4710bb7.webm`, 400 × 400 à 60 images par seconde, ramenée à 200 × 200 et 30 images par seconde en WebP animé avec transparence) ; la fenêtre GPUI l'embarque (`window/connecting/`).
- `fonts/` : les polices des styles de nom d'affichage, avec leurs licences (`crates/common/look` les embarque, `scripts/release_package.py` copie les licences dans les paquets).
- `illustrations/` : les images en couleur du client web de Discord, en SVG ; `no-pins.svg` est son image `1772d54cb566d95b.svg`, celle des messages épinglés vides (`crates/gpui/zones/side/src/found/pins/`).
- `icons/` : les icônes SVG (`crates/gpui/kit/build.rs` en tire l'énumération `Icon`, la barre système prend `logo.svg`).
  Les `viewer-*.svg` de la visionneuse suivent la même règle (loupes et flèches).
  Les `settings-*.svg` sont les remplaçants des icônes de la navigation des réglages : ils reprennent un dessin
  du dossier, et `scripts/fetch-logos` pose à leur place celui de Discord (`discord_assets.py`).
