# channel

## Qui fait quoi

- `room.rs` : un salon ou un fil. Encres relevées sur le client web : nom et icône en
  `--channels-default` (`channel_text`) ; au survol le nom passe en `--text-strong`, l'icône ne
  change pas ; choisi, nom et icône en `--text-strong` ; non lu, l'icône en `--icon-subtle`
  (`secondary`). Un salon rendu muet (ou verrouillé) n'est pas grisé en entier : son nom
  (émojis compris, par opacité 0,5 sur le bloc du libellé) et son icône prennent `--text-muted` à
  40 % sous un thème client (`MUTED_CHANNEL_TINT`, plein sans thème client) et l'opacité 0,5 de
  Discord ; au survol, `--text-strong` à 0,5 pour le nom, et pour l'icône sous un thème client. Le
  fond de survol reste plein.
- `person.rs` : une personne dans un salon vocal : qui parle, son micro, son casque, sa vidéo, son
  partage à regarder ; le clic ouvre son profil, le clic droit son volume.
