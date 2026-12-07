# model

## Qui fait quoi

- `input.rs` : `TextInput`, sa création et ses réglages (`placeholder`, `multiline` avec le nombre de lignes montrées au plus, `bare` sans fond ; `area`, dans `view/field`, une zone haute dont le texte commence en haut).
- `content.rs` : lire, remplacer et vider le texte, le texte indicatif et le focus. `set_text` n'émet pas d'évènement.
- `event.rs` : `TextInputEvent` : texte changé par la saisie, validation (Entrée), abandon (Échap).
