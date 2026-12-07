# reactions

La fenêtre « Réactions » : un onglet par émoji (ou par réponse d'un sondage) et, à droite, les personnes qui ont réagi.

## Qui fait quoi

- `dialog.rs` : `Reactions`, montrée tant que `AppState::reactions` existe ; Échap et la croix envoient `CloseReactions` ; le défilement près de la fin envoie `MoreReactors`.
- `body.rs` : la colonne des onglets et la liste défilante. Pour un sondage, mesures du
  client web : filet sous le total sur toute la largeur, liste qui commence au filet (12 px
  au-dessus des lignes), 16 px sous la liste au lieu des 24 de la fenêtre commune.
- `columns/` : la colonne de gauche (émojis, ou réponses d'un sondage) et le titre.
- `people.rs` : les lignes (visage, nom, pseudo) et la croix de retrait, montrée au survol pour sa propre réaction ou avec la permission de modérer, qui envoie `RemoveReactor`.

## Pourquoi

Le cœur charge les personnes par pages de 100 (`crates/application/src/reactions.rs`) ; la fenêtre ne fait que les montrer et demander la page suivante.
