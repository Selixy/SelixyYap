# profile

Un profil : bannière, avatar, nom, identifiant, pronoms, statut, activités, bio, dernière connexion, dates
d'arrivée et rôles.

## Qui fait quoi

- `panel.rs` : `ProfilePanel`, la bio analysée une fois par profil reçu et l'effet en cours (`Run`).
- `view/` : `SheetLook` (dont `SheetLook::of`, qui lit l'effet porté dans l'état), `ProfilePanel::sheet`, le profil assemblé, `ProfilePanel::panel`, le panneau à côté d'un message
  privé à deux (une carte arrondie dont le pied porte le bouton du profil complet), et `full_profile`, le bouton du profil complet.
- `sheet/` : les parties du profil (dont `mutuals.rs` : trois avatars et les nombres d'amis et de serveurs en commun). Le nom montré est le surnom de l'ami s'il en a un.
- `cosmetic/` : l'effet de profil par-dessus la fiche et le cadre autour.
