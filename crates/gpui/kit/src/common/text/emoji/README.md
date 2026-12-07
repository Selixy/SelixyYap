# emoji

La règle des émojis : tout texte les montre en images, sans code à chaque endroit.

## Qui fait quoi

- `rule.rs` : la règle elle-même, ce que le moteur de texte de GPUI demande (voir `vendor/gpui/README.selixyyap.md`).
- `install.rs` : `set_emoji_sources` pose la règle, avec les sources ajoutées à celle de Discord ; `set_custom_emojis`, par où la session donne les images des émojis personnalisés.
- `twemoji.rs` : `Twemoji`, un émoji en élément à un côté donné (sélecteur, réactions), et `lone_emoji`, un émoji seul (de n'importe quelle source) à un côté donné.

## Comment

Un texte s'écrit comme n'importe quel texte. Le côté d'une image est la taille de police multipliée par `metrics::INLINE_EMOJI_SCALE`, sans marge (client web : 18 px à 16 px dans un nom de salon, `img.emoji` de 14 px à 12 px dans un statut ; le web dessine les noms de salon avec une police d'émojis, la demande est des images). Les polices à chasse fixe (`code_family`) gardent les caractères.

## Pourquoi

Une règle générale plutôt que des correctifs partout : la demande de Selixy.
