# feed

## Qui fait quoi

- `entry.rs` : `Entry` et `entry_card`, un message dans sa carte, sous le nom de son salon et, à droite, sa catégorie avec l'icône de dossier, comme le client web.
  Un résultat de recherche (mesuré sur le web) a le fond opaque `--background-base-lower`
  (`plain_theme().chat`), le bord `--border-subtle` et 6 px de marge haute et basse ; les épinglés
  gardent leur fond teinté.
- `feed.rs` : `Feed`, les messages partagés avec le dessin, recopiés seulement quand ils changent.
