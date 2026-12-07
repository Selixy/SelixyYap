# selixyyap-spell

Vérification orthographique : trouve les mots mal orthographiés d'un texte.

## Qui fait quoi

- `lib.rs` : `configure` (réglages), `epoch` (change à chaque réglage), `languages` (les langues choisies), `misspellings`.
- `checker.rs` : les dictionnaires chargés et les réglages ; un mot est juste si une langue choisie le connaît, ou un mot propre.
- `files.rs` : cherche les dictionnaires hunspell (`SELIXYYAP_DICTIONARIES`, puis `hunspell`, `myspell` sous `XDG_DATA_DIRS`, `~/.local/share/hunspell`).
- `words.rs` : découpe un texte en mots ; ignore liens, mentions, `:emoji:`, `#salons`, `/commandes`, code entre accents graves, mots collés à un chiffre ou en capitales.

## Comment

Les dictionnaires hunspell sont lus par `spellbook`, en Rust (aucune bibliothèque système). Ils se chargent au premier texte vérifié et sont lâchés quand leur langue est retirée. Le vérificateur vit par thread : la fenêtre l'interroge sur son thread.

## Pourquoi

Discord souligne les mots inconnus d'une ligne ondulée rouge, sans rien proposer ; les suggestions seront un plugin.
