# devices

## Qui fait quoi

- `section.rs` : les deux colonnes, micro et haut-parleur, et la note quand aucun périphérique n'existe.
- `column.rs` : une colonne : la liste réelle des périphériques (`device_rows`), le choix envoyé par `Command::Microphone` ou `Command::Speaker`, et le curseur.
- `volume.rs` : `on_volume`, qui écrit le volume dans `layout.voice` avec `set_volume` (`selixyyap_settings`) et le garde au relâchement.
