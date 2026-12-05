# reactions

La fenêtre « Réactions » : un onglet par émoji (ou par réponse d'un sondage) et, à droite, les personnes qui ont réagi.

## Qui fait quoi

- `dialog.rs` : `Reactions`, montrée tant que `AppState::reactions` existe ; Échap et la croix envoient `CloseReactions` ; le défilement près de la fin envoie `MoreReactors`.
- `tabs.rs` : les onglets, un clic envoie `ShowReactors`.
- `people.rs` : les lignes (visage, nom, pseudo) et la croix de retrait, montrée au survol pour sa propre réaction ou avec la permission de modérer, qui envoie `RemoveReactor`.

## Pourquoi

Le cœur charge les personnes par pages de 100 (`crates/application/src/reactions.rs`) ; la fenêtre ne fait que les montrer et demander la page suivante.
