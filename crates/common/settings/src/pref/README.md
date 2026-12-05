# pref

## Qui fait quoi

- `value.rs` : `Pref`, un réglage et sa nouvelle valeur, et les valeurs offertes
  (`TEXT_SIZES`, `GROUP_SPACINGS`, `ZOOMS`).
- `apply.rs` : `Desk::pref`, qui applique un réglage et rend ceux que la fenêtre traite
  elle-même (plugins, repli des réglages avancés, démarrage à la connexion, liens Discord) ;
  la langue, le volume de chaque son et `Desk::try_sound`.
- `groups/` : les réglages par famille.
- `privacy.rs` : les filtres anti-spam et les sources de demandes d'ami.
