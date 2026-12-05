# class

Les classes de style du texte d'un message, à la façon des classes CSS de Discord.

## Qui fait quoi

- `class.rs` : `Class`, et `Class::of` qui range un `Run`.
- `spec.rs` : `Spec`, ce que chaque classe dessine (encre, fond, coins, marges).

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

### `class.rs`

Les classes de texte et celle d'un `Run`, dans l'ordre de Discord :
spoiler, code, mention, texte coloré, lien, texte simple.

### `spec.rs`

Ce que chaque classe de texte dessine : encre, fond, coins, marges.
Une seule définition par classe, partagée par tous les messages.
