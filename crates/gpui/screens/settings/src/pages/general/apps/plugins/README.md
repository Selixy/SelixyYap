# plugins

La page « Plugins » des réglages (groupe « Autre ») : une fonction propre à SelixyYap, que Discord n'a pas. Elle reprend le contenu et les textes de la page de l'ancienne fenêtre, avec les éléments des autres pages de réglages.

## Qui fait quoi

- `page.rs` : le titre et « Ajouter » (menu : importer un ZIP), la recherche (nom, identifiant, description), les listes « Installés » et « Disponibles ». « No plugin matches. » ne répond qu'à une recherche : sans plugin décrit, la page n'a aucune liste.
- `row.rs` : une ligne par plugin : nom, identifiant, description, chemin du programme, état, puis « Ajouter » ou l'interrupteur « Activer » ; sous la ligne, où poser le programme quand il est introuvable.
- `panel.rs` : `PluginsPanel`, ce que la page retient tant que les réglages sont ouverts.
- `actions/` : ce que font les boutons.

## Pourquoi

La liste (`catalogue`) est relue à l'ouverture de la page et après un import, jamais à chaque dessin.

La page ne lance rien : elle écrit `plugins.<id>` dans `layout.json`, puis la session met à jour les offres : les champs commencent ou cessent d'écouter, et le programme qui n'est plus offert s'arrête. L'état d'un plugin se lit à chaque dessin de la page seulement.
