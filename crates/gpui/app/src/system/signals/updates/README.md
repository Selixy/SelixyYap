# updates

`Updates` : la mise à jour de SelixyYap, comme dans l'application de bureau de Discord. La barre de titre lit `updates(cx)`, `shown()`, et envoie le clic à `clicked`.

## Qui fait quoi

- `model.rs` : l'entité, son étape (`Stage`) et ce que la barre de titre en montre (`Shown`).
- `look.rs` : la recherche au démarrage puis toutes les 6 heures, et le téléchargement.
- `find.rs` : ce qu'une recherche trouve : rien, une version à installer, ou une page à ouvrir quand cette copie ne peut pas se remplacer.
- `install.rs` : le clic, avec la confirmation de Discord en vocal, puis l'installation et la relance.

## Règles

- Une version compilée depuis les sources et l'aperçu ne cherchent rien.
- Quitter sans avoir cliqué efface le téléchargement.
- Couper « Rechercher des mises à jour » retire l'icône et efface le téléchargement.
