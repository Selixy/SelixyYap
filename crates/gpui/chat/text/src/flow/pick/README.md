# pick

Ce qu'un bloc de texte offre à la sélection : `Placed` implémente `Flow` (position la plus proche d'un point, mot, ligne, texte copié où un émoji vaut son caractère ou son `:nom:`), et `highlight` peint les rangées choisies sous le texte, avec la prolongation d'un espace à la fin des lignes que la sélection dépasse.

`Bind` relie un bloc à la `Selection` de la liste : la clé de sa place et l'enregistrement à chaque image.

`found_ranges` (dans `bind.rs`) rend les passages d'un texte qui reprennent les mots cherchés, sans tenir compte de la casse ; `paint/under.rs` les peint sous le texte, comme le surlignage des résultats de recherche de Discord. Les mots viennent de `ChatContext::found`.
