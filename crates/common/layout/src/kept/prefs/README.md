# prefs

Les pages de réglages hors voix, chacune sous sa clé ; `None` est la valeur par défaut, activée pour la plupart des interrupteurs.

## Qui fait quoi

- `base.rs` : `Prefs` et `cosmetics`, les interrupteurs de profil. `hour_cycle` : 0 automatique, 1 sur 12 heures, 2 sur 24 heures ; absent, il suit `twelve_hour_clock`. `date_format` : un rang dans `clock::DateFormat::ALL`, absent il suit la langue et l'horloge. `text_size` : 0 petit, 1 normal, 2 grand.
- `spacing.rs` : l'espace au-dessus d'un groupe de messages (`set_group_gap`, `GROUP_GAP_CHOSEN`, `NOT_CHOSEN`, `apply_spacing`).
- `values.rs` : `Animate`, le moment où les images s'animent, et `Kept`, ce qui est gardé d'un plugin.
