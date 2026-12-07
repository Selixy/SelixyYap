# file

## Qui fait quoi

- `name.rs` : `suggested_name`, le nom proposé pour un fichier enregistré : son propre nom, sans
  dossier, sans caractère de contrôle ou caché ni point en tête.
- `offers.rs` : `MediaOffers`, ce qu'une image ou une vidéo propose : copier l'image, enregistrer,
  le lien.
- `size.rs` : `details_size`, la ligne « Taille » des détails : dimensions et poids en mégaoctets
  d'un million d'octets, arrondi au-dessus, comme le client web (318 Ko s'y lisent « 1 Mo »). Les
  envois de Discord s'arrêtent à 500 Mo : pas de gigaoctets.
- `tests.rs` : les tests du nom et de la taille.
