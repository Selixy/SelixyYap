# template

La page « Modèle de serveur ».

- `page.rs` : le modèle chargé et ce qui est saisi (titre 100 signes au plus, description 120). Le
  titre doit avoir deux signes. Un modèle existant renommé s'enregistre par la barre commune.
- `input.rs` : générer, synchroniser, supprimer (après confirmation). `busy` distingue ces envois
  d'un enregistrement, pour que la barre « modifications non enregistrées » reste cachée.
