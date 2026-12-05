# anchored

Le menu ancré à une position de l'écran, ouvert par `ChatEvent::PersonMenu` (le menu d'une personne), par `ChatEvent::BellMenu` (la cloche d'un salon) ou par `ChatEvent::ProfileMenu` (les ronds de la bannière d'un profil), que la `Session` réémet.

- `state.rs` : `AnchoredMenu`, sa cible (`Anchor`), son ouverture et sa fermeture.
- `view.rs` : le dessin, qui s'appuie sur `person_menu`, `bell_menu` ou `profile_menu` de `selixyyap-gpui-nav` (les choix de `Application::person_choices`, les deux entrées de sourdine et de niveau de la cloche, ou l'entrée unique d'un ami ou d'une demande envoyée).
