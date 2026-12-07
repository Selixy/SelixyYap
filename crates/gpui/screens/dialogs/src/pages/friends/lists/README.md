# lists

- `contacts/` : les amis (`mod.rs`), leur filtre et leur tri (`filter.rs`).
- `pending.rs` : les demandes reçues puis envoyées, et leur réponse.
- `blocked.rs` : les personnes bloquées et leur déblocage.
- `parts/` : les morceaux des lignes.
  - `row.rs` : la ligne d'une personne, le bouton rond, la recherche (icône dans une case de 30 px à 4 px du bord, texte 4 px après, comme `icon_0PLWhS`), le titre de liste (le texte avec son `{}` et le nombre) et la liste vide.
  - `label.rs` : le nom d'un ami, avec son style de pseudo et son tag de serveur (selon les réglages d'apparence). Le nom ne rétrécit pas :
    laissé libre, il se coupait alors que la ligne a la place.
  - `status.rs` : le texte d'état sous le nom : l'activité en cours (icône, nom) ; en salon vocal, le haut-parleur vert 14 px et « Dans un salon vocal » (14 px, graisse 500), sans infobulle ; puis l'émoji et le texte personnalisés, ou la présence.
  - `more.rs` : le bouton « plus » et son menu (appel vidéo, appel vocal, retirer l'ami). L'appel vidéo n'est actif que si une conversation privée existe déjà ; retirer l'ami passe par la boîte `Unfriend` de `modals/`. Le clic droit sur la ligne d'un ami ouvre le menu d'une personne de la barre latérale (`person_menu`), comme le client web.
