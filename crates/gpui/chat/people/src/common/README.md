# common

Ce que les modules de la crate partagent.

## Qui fait quoi

- `click.rs` : `opens_person`, le clic qui émet `ChatEvent::Person`.
- `friend/` : la ligne d'état d'un ami (page Amis, amis en commun).
- `status/` : `StatusLine`, la ligne d'état sous un nom, et son haut-parleur de salon vocal.
