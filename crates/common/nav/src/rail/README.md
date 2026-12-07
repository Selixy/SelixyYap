# rail

## Qui fait quoi

- `marks.rs` : `Marks`, `server_selected`, `counted_rooms` et `server_marks`.
- `directs.rs` : les messages privés en attente, les marques de leur accueil et
  `rooms_by_id`.
- `folders.rs` : `rail_groups`, les serveurs seuls ou par dossier,
  `folder_name`, la couleur et l'aperçu d'un dossier. Le rail montre la liste
  de Discord telle quelle : rien n'est masqué.
  Un dossier sans nom prend celui du client web (module `36412` de son code) :
  les noms de ses serveurs dans l'ordre, tant qu'ils tiennent dans un budget de
  64 caractères (le premier toujours, un nom trop long est sauté et les suivants
  restent candidats), puis « , ... » s'il en manque.
