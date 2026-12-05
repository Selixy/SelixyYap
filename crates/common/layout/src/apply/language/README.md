# language

## Qui fait quoi

- `texts.rs` : `load_translations`, les traductions du dossier `lang` (`SELIXYYAP_LANG`, sinon celui à côté du programme, sinon celui des sources) et celles des plugins du dossier de données.
- `choice.rs` : la langue choisie, sinon celle du système, sinon l'anglais (`apply_language`), et les langues de l'orthographe.
- `clock/` : l'horloge et les dates.
