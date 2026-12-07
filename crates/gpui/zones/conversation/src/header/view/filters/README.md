# filters

Le panneau sous le champ de recherche de l'en-tête, tant qu'il est actif.

## Qui fait quoi

- `mod.rs` : `filters`, le panneau et son titre, selon le texte du champ. Mesures du web
  (`container_cbVzxY`) : 356 px de large, collé sous l'en-tête (y 81) à 12 px du bord droit de la
  fenêtre, marges 12/8 px, bord `--border-subtle` (`border_subtle`), ombre `popout_shadow` ; titre
  de groupe de 29 px de haut.
- `rows.rs` : les lignes des filtres (« D'un utilisateur spécifique », « Envoyé dans… »…), 44 px de
  haut, 4 px d'écart, icône de 20 px à 8 px du texte, coins de 8 px ; et la ligne d'une personne,
  28 px de haut.
- `people.rs` : `from_query`, qui lit ce qui suit « de: », et la liste des membres qui correspondent.

## Comment

Un clic sur un filtre écrit son début dans le champ. Après « de: », la liste des membres du salon se filtre
sur ce qui est tapé ; un clic sur une personne écrit `de:` suivi de son pseudo.
