# search

Les résultats d'une recherche, dans un panneau à droite. La croix du champ de recherche et Échap envoient une recherche vide ; le saut
ouvre le salon du message.

## Qui fait quoi

- `results.rs` : `Results`, la liste virtualisée suivie du cœur, les noms de salons et de catégories, et le titre.
- `view.rs` : le panneau, son attente, son vide, son échec, ses messages et l'attente de la page suivante.
  Les cartes laissent à droite la place de la barre de défilement (16 + 8 px), comme le web.
- `commands.rs` : les actions envoyées au cœur ; `load_on_scroll` demande la page suivante quand la liste approche de sa fin.
