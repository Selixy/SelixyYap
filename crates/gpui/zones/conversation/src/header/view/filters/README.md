# filters

Le panneau sous le champ de recherche de l'en-tête, tant qu'il est actif.

## Qui fait quoi

- `mod.rs` : `filters`, le panneau et son titre, selon le texte du champ.
- `rows.rs` : les lignes des filtres (« D'un utilisateur spécifique », « Envoyé dans… »…) et la ligne d'une personne.
- `people.rs` : `from_query`, qui lit ce qui suit « de: », et la liste des membres qui correspondent.

## Comment

Un clic sur un filtre écrit son début dans le champ. Après « de: », la liste des membres du salon se filtre
sur ce qui est tapé ; un clic sur une personne écrit `de:` suivi de son pseudo.
