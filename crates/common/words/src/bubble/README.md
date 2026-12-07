# bubble

- `state.rs` : `Bubble`, les mots proposés pour un texte, celui qui est allumé.
  `answered` range la réponse de l'extension ; une fermeture tient tant que le mot ne
  change pas.
- `pick.rs` : prendre le mot allumé (une espace suit, sauf s'il y en a une) ou fermer.
- `language.rs` : la langue des mots, toutes mêlées puis chacune, en tournant.
