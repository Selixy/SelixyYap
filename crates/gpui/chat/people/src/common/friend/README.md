# friend

La ligne d'état d'un ami, partagée par la page Amis et par les amis en commun d'une fiche de profil.

## Qui fait quoi

- `line.rs` : `friend_line`, l'activité en cours, le salon vocal et le statut personnalisé. `FriendLine` dit
  si la personne est en vocal et si la présence s'écrit quand il n'y a rien d'autre (page Amis seulement : les
  amis en commun n’écrivent pas « Hors ligne »). Quand « Dans un salon vocal » s’écrit, la présence ne le suit
  pas, comme sur le web.
- `activity.rs` : `current_activity` et `activity_glyph`, aussi utilisés par les cartes « En ligne ».
- `voice.rs` : « Dans un salon vocal ». Le haut-parleur est celui de `voice_icon` (`../status`). La taille du texte vient de la ligne qui l'accueille.
