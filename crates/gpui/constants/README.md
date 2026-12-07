# selixyyap-gpui-constants

Les éléments récurrents de la fenêtre GPUI, définis une seule fois : les icônes et les émojis.

## Qui fait quoi

- `build.rs`, `build/` : génèrent ce que le binaire embarque, l'énumération `Icon` (depuis les SVG de `crates/common/assets/icons/`) et le bloc des images Twemoji (depuis `vendor/twemoji/72x72`).
- `src/icon/` : `Icon` (`trash-2.svg` donne `Icon::Trash2`) `Assets`, la source d'assets GPUI qui sert les icônes, et les images récupérées (`fetched_file`).
- `src/emoji/` : les sources d'émojis (`EmojiSource`, `find_emojis`), `has` (l'image d'un émoji existe), `image` et `file_image` (l'image décodée à la taille voulue).

## Comment

L'API s'importe de la racine : `selixyyap_gpui_constants::{Assets, Icon, EmojiSource, find_emojis, has, image}`. Les éléments qui dessinent (`Glyph`, `Twemoji`) et la règle posée dans le moteur de texte sont dans `selixyyap-gpui-kit`, qui réexporte `Icon` et `Assets`.

## Pourquoi

Une seule source pour les icônes et les émojis : le client web de Discord affiche tous ses émojis de texte par images Twemoji, jamais par la police.
