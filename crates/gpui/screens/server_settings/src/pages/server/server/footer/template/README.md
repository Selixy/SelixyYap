# template

La page « Modèle de serveur », copie du composant du web (`descriptionBox_5tsZcq`).

- `page.rs` : introduction, cadre des règles, filet, titre, description, puis « Générer un modèle »
  ou le modèle existant. Écarts de 20 px (`divider_5tsZcq`, `stack` du web).
- `rules.rs` : les deux colonnes « copieront » et « ne copieront pas » (`descriptionRow_5tsZcq` :
  icône de 20 px, 16 px avant le texte, 16 px entre les lignes).
- `existing.rs` : lien `https://discord.new/<code>`, synchroniser (si des changements attendent),
  supprimer (avec confirmation) et aperçu. Cet état est écrit d'après le code du web, faute de modèle
  sur le serveur du banc ; l'aperçu ouvre le lien dans le navigateur, le web ouvre une fenêtre.
- `fields.rs` : les deux champs.

Non porté : le message du web quand tous les salons ne sont pas visibles.
