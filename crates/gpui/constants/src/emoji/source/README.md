# source

Une source dit quels morceaux d'un texte sont ses émojis et quelle image les dessine.

## Qui fait quoi

- `rule.rs` : `EmojiSource`, ce qu'elle rend (`FoundEmoji`, `EmojiArt`) et `find_emojis`, qui réunit les sources.
- `discord.rs` : `DiscordEmojis`, la source de base (Unicode et `<:nom:id>`), et `only_emoji`.
- `listed.rs` : `ListedEmojis`, une source faite d'une liste de codes et de fichiers image (PNG).
- `scan.rs` : la recherche des séquences ZWJ, variantes, drapeaux, tons de peau et émojis personnalisés.

## Règles

Discord passe d'abord : une autre source ne reprend pas un morceau déjà pris. Une plage qui coupe un caractère est écartée. Un texte ASCII sans `<:` n'est pas parcouru ; seuls les caractères qui peuvent commencer un émoji sont cherchés dans le bloc, donc un texte sans émoji n'alloue rien.
