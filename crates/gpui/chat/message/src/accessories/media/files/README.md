# files

## Qui fait quoi

- `text/` : l'aperçu des fichiers texte et code.
- `card.rs` : les cartes de fichiers d'un emplacement ; un clic émet
  `ChatEvent::Attachment`.
- `voice.rs` : un message vocal : lecture, forme d'onde et durée ; un clic émet
  `ChatEvent::Attachment`.
