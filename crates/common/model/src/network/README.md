# network

Le réseau d'un salon : Discord, ou une messagerie qu'un plugin apporte. L'identifiant d'un salon nomme son réseau : ceux de Discord se construisent dans `crate::discord_ids`, ceux d'une messagerie commencent par son préfixe (`<préfixe>:<compte>:<conversation>`), et tout autre identifiant se lit comme celui de Discord.

## Qui fait quoi

- `kind/` : `Network`, `Discord` ou `Plugin(place)`. `of` le lit dans un identifiant, `from_prefix` dans le nom que le plugin donne, `label` est le nom affiché. Dans les fichiers enregistrés, un réseau s'écrit par son nom.
- `known/` : les messageries connues. `Messenger` est ce que dit la description du plugin ; `register` en ajoute une ou met à jour celle du même nom ou du même préfixe ; `messengers` liste celles qui ont un plugin. `stand_ins` tient lieu de plugins dans les tests (feature `stand-ins`).
- `capabilities.rs` : ce que SelixyYap sait faire dans les salons d'un réseau ; l'interface suit ces valeurs au lieu de demander quel est le réseau.
- `LARGE_GROUP` : au-delà de ce nombre de participants, la liste des messages privés ne montre pas le groupe d'une messagerie.

## Pourquoi

Le code ne connaît aucune messagerie par son nom : sans plugin, seul Discord existe. Un nom lu dans un fichier enregistré sans que son plugin soit là garde sa place, et le plugin la reprend quand il arrive.
