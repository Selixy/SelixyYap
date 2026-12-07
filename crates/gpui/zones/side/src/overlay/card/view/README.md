# view

Le dessin de `PersonCard` : le popout près du clic, ou la modale du profil complet.

## Qui fait quoi

- `content.rs` : `close`, qui envoie `CloseProfile` ; le contenu de la fiche, ses actions (message, modifier,
  agrandir) et le bas de la carte du compte ; Échap la ferme.
- `popout.rs` : `popout`, la carte près du clic (ou au-dessus du panneau de compte pour la carte du compte),
  entourée de son cadre ; `WIDTH`, sa largeur.
- `modal.rs` : `full`, la modale du profil complet (962×704) : la fiche de 400 px, qui descend jusqu'au
  bas et défile, les onglets à droite, et les couches du cadre quand la fenêtre a la place
  (`room_for_frame`). Le cadre se pose sur le rectangle de la fiche, pas sur celui de la modale, qu'il
  dépasse : il est donc dessiné par `Modal::decorate`, hors du découpage de la modale.
- `render.rs` : le choix entre les deux, avec les sous-menus du statut et des comptes pour la carte du compte.
