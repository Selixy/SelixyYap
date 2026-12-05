# emoji

Le dessin des émojis Unicode : des images Twemoji, jamais la police du système.

## Qui fait quoi

- `twemoji.rs` : `Twemoji`, un émoji en image à un côté donné, le texte à défaut.
- `rich.rs` : `RichText`, un texte dont chaque émoji (séquences ZWJ, variantes, drapeaux, tons de peau) devient une image alignée sur la ligne ; quand la place manque, les morceaux de texte rétrécissent et se terminent par « … » (`text-overflow: ellipsis` de Discord), les images gardent leur taille. Les émojis personnalisés (`<:nom:id>`, `<a:nom:id>`) passent par `.custom(…)`, qui reçoit l'identifiant et le côté et rend l'image (`rich` de `selixyyap_chat::people` la fournit) ; sans cela le nom s'écrit `:nom:`.

`.flush()` : les émojis se posent au bas de la ligne et sans marge de côté (ligne d'état d'une liste).

## Comment

`RichText` prend la taille de la police héritée, multipliée par `metrics::EMOJI_TEXT_SCALE` ; `.side(…)` la fixe. Un texte sans émoji reste un simple texte. Le découpage et les images viennent de `selixyyap-gpui-constants` : une seule source.

## Pourquoi

Le client web de Discord affiche tous ses émojis de texte par images Twemoji.
