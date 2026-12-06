# Page Voix & Vidéo

Toutes les sections de la page, dans l'ordre du client web : Voix, Caméra, Streaming, Sons, Soundboard, Avancé.

- `mod.rs` : assemble les sections de la page.
- `input/` : la section Voix (micro, haut-parleur, test, profil d'entrée audio, suppression du bruit, réglages avancés).
- `video/` : les sections Caméra et Streaming.
- `sounds/` : la section Sons (activation et aperçu des sons d'appels) et la section Soundboard.
- `advanced.rs` : la section Avancé (paramètres de diagnostic, réinitialisation).

Les contrôles qui n'ont pas de réglage dans le modèle de réglages (aperçus caméra et stream, test du micro, Soundboard hors volume) sont affichés désactivés.
