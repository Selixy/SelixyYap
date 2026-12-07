# tabs

Le volet de droite de la fiche complète : les onglets Tableau, Activité, Liste de souhaits, amis en commun et
serveurs en commun.

## Qui fait quoi

- `mod.rs` : `tabs`, la barre d'onglets et l'onglet montré.
- `lists/` : les amis et les serveurs en commun.
- `board/` : l'onglet Tableau.
- `panes.rs` : `Pane` et les onglets proposés (`offered`).
- `stuff/` : l'activité récente et la liste de souhaits.

## Comment

- La barre reprend le web : onglets soulignés (`Tab::ruled`), 24 px d'écart, filet de 1 px dessous.
- Choisir Tableau, Activité ou Liste de souhaits envoie `OpenProfileTab`, qui charge les données de l'onglet.
- Comme le web, chez une autre personne « Liste de souhaits » n'apparaît que si la liste est publique et
  non vide ; la fenêtre la demande donc dès son ouverture. Chez soi l'onglet est toujours là et les onglets
  « en commun » n'y sont pas.
- Le premier onglet proposé est ouvert d'office (Tableau s'il y a des jeux, sinon Activité) et ses données
  sont demandées à l'ouverture de la fenêtre (`person.rs`, `open_first_tab`).
