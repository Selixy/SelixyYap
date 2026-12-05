# confirm

La confirmation avant de supprimer un message, tant que l'état porte `confirm_delete`.

## Qui fait quoi

- `state/` : `ConfirmDelete`, son suivi de la session et la réponse.
- `view/` : la `Modal`.

## Comment

La question, le message tel qu'il s'affiche, Annuler et Supprimer. Échap, la croix et le fond
annulent ; Entrée supprime. La modale est différée pour passer au-dessus des zones voisines.
