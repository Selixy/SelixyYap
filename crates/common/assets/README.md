# assets

Les fichiers que les crates embarquent ou que les paquets recopient, sans code.

## Qui fait quoi

- `animations/` : `connecting.webp`, l'animation de l'écran de connexion du client web de Discord (sa vidéo sombre `7ba7fcf2c4710bb7.webm`, 400 × 400 à 60 images par seconde, ramenée à 200 × 200 et 30 images par seconde en WebP animé avec transparence) ; la fenêtre GPUI l'embarque (`window/connecting/`).
- `fonts/` : les polices des styles de nom d'affichage, avec leurs licences (`crates/common/look` les embarque, `scripts/release_package.py` copie les licences dans les paquets).
- `icons/` : les icônes SVG (`crates/gpui/kit/build.rs` en tire l'énumération `Icon`, la barre système prend `logo.svg`).
