# tests

Les tests du découpage d'un texte en mots et en émojis.

## Qui fait quoi

- `unicode.rs` : les émojis Unicode et le texte seul.
- `status.rs` : les émojis personnalisés d'un statut et `only_emoji`.
- `allocations.rs` : un texte sans émoji n'alloue rien (allocateur qui compte).
- `sources.rs` : une autre source (factice) ajoutée à celle de Discord.
