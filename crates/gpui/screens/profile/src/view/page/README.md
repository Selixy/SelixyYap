# page

La page de l'éditeur de profil, comme le client web la dessine : le panneau de gauche, la fiche
modifiable au centre, le volet de droite et la barre des modifications non enregistrées.

## Qui fait quoi

- `mod.rs` : `page`, l'assemblage, et le bouton de fermeture.
- `card.rs` : la fiche au centre, dont le pseudonyme, les pronoms et la bio sont des champs.
- `side.rs` : le volet de droite (Tableau, Activité, Liste de souhaits) et `Pane`.
- `bar.rs` : la barre « modifications non enregistrées » avec Réinitialiser et Enregistrer.

## Comment

- L'aperçu vient de l'éditeur du cœur (`preview`) : chaque frappe y est rejouée.
- Le bas de la fiche est un bouton « Envoyer un message » inactif, comme sur le web.
