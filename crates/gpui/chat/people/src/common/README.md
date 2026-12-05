# common

Ce que les modules de la crate partagent.

## Qui fait quoi

- `click.rs` : `opens_person`, le clic qui émet `ChatEvent::Person`.
- `rich.rs` : `rich`, un `RichText` dont les émojis personnalisés (`<:nom:id>`) se dessinent avec les images du cœur (`Pictures`, `emoji_picture_by_id`) ; un emplacement vide tient la place le temps du chargement.
- `voice.rs` : `voice_mark`, le haut-parleur vert (12 px) d'une personne en salon vocal, avec l'infobulle « Dans un salon vocal (salon) » posée au-dessus de l'icône, centrée, au survol (`above_tip` du kit).
- `status.rs` : `StatusLine`, la ligne d'état sous un nom (liste des MP, membres) : icône de l'activité en cours (manette verte pour un jeu, grise sinon) avec une infobulle au nom de l'activité, puce quand un statut personnalisé suit, puis le statut (émoji personnalisé en image) ou, sans statut, le nom de l'activité ; le texte se tronque par « … ».
