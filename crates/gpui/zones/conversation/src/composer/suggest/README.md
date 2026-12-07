# suggest

Les propositions pendant la frappe : `@` personnes et rôles, `#` salons, `:` emojis, `/`
commandes d'applications. La logique vient de `selixyyap-suggest`. Ces listes passent avant
la bulle des mots (`selixyyap-gpui-words`) : `listing` le lui dit.

## Qui fait quoi

- `state/` : `Suggest`, ce qu'il suit et les touches.
- `view/` : la liste au-dessus du composeur et les pastilles d'une commande.
