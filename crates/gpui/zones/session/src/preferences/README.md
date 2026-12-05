# preferences

Les préférences de la personne, lues dans `layout.json` par `selixyyap-layout`. Ces fichiers ne
font que lire ; les salons, réactions et stickers retenus sont écrits par `session/backend/`.

## Qui fait quoi

- `apply.rs` : `apply_language(root)` charge les traductions et la langue seules, avant que l'aperçu local compose ses données ; `apply_preferences(cx, root)` charge les traductions, la langue, l'horloge et pose le
  thème choisi ; `restore` lit le layout de la session, le transmet au cœur, applique les réglages
  vocaux et les jeux ajoutés, et dit au client si la frappe se partage. Un réglage qui ne va qu'au
  backend (`needs_backend`) attend qu'il y en ait un ; `session/backend/` l'envoie à chaque
  backend démarré.
- `view.rs` : membres masqués, profil masqué, barre de titre du système (`None` : le bureau
  décide), horloge et format 12 heures.
- `layout.rs` : le layout entier, les épinglés, la suggestion des commandes slash et le bouton d'envoi.
- `text.rs` : le menu du clic droit des champs de saisie (`Session::text_menu`, celui de l'application de bureau de Discord) et les réglages qu'il bascule (correcteur, commandes slash, bouton d'envoi).
- `lists.rs` : les catégories repliées et les dossiers ouverts.
