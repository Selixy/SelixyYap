# poll

## Qui fait quoi

- `card.rs` : la carte du sondage, comme le client web de Discord la dessine (`container`,
  472 px au plus) : la question, la consigne tant qu'il est ouvert (« Sélectionne une
  réponse »), les réponses et le pied.
- `answer.rs` : une réponse (50 px de haut au moins, son contour d'1 px peint autour, par une marge négative, comme l'`outline` du web), son emoji, son texte ; une fois les
  résultats montrés (sondage voté ou terminé), ses votes, son pourcentage arrondi et sa barre.
  Encres de la réponse (`PollInk` du kit) : gagnante d'un sondage terminé (contour et barre
  verts), votée par ce compte (contour et barre de l'accent, coche dans un rond), normale.
- `footer.rs` : le pied, le nombre de votes puis « ∙ » et le temps restant (jours, heures,
  minutes) ou « Sondage terminé » ; « Supprimer le vote » quand ce compte a voté et que le
  sondage est ouvert, qui envoie un vote vide (`ChatEvent::Unvote`).
