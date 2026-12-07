# viewer

La visionneuse en plein cadre, ouverte par `ChatEvent::Attachment`, que la `Session` réémet.

## Qui fait quoi

- `state/` : `Viewer`, ce qu'elle montre, son ouverture, sa fermeture et ses actions.
- `media/` : l'image en mémoire graphique, le zoom et la vidéo.
- `view/` : le dessin.

## Comment ça s'utilise

```rust
cx.new(|cx| Viewer::new(session, window, cx))
```

Elle se pose en dernier enfant de la racine de la fenêtre. Les vidéos se lisent dans le
processus que le programme lance par `selixyyap_instance::run_stream_worker` ; la vue réveille la
fenêtre à chaque image. Une vidéo qui échoue montre son affiche, la raison et le lien à ouvrir
hors de la fenêtre.

## Ce qu'elle fait

- Image : l'aperçu puis l'image entière du cœur, ouverte et fermée par le ressort du client
  web ; clic pour zoomer à 2,5 sur le point, glisser ou molette pour s'y déplacer, clic pour
  revenir.
- Flèches, vignettes et Espace : l'image ou la vidéo précédente et suivante du message.
- Vidéo : lecture, pause, déplacement et son ; Espace.
- Message vocal : lecture et pause.
- Fichier texte avec un aperçu : la fenêtre de texte, son nom et le menu
  « Plus », sans la barre du haut, même tant que le texte arrive : la barre
  recouvrirait le texte.
- Autre fichier, dont un son joint : enregistrer ou ouvrir le lien.
- Fichier qui attend son téléchargement : le clic le demande (`BridgeFetch`).
- Ouvrir le lien hors de la fenêtre : seulement une adresse web que `links::openable` accepte
  (`http` ou `https`, sans identifiant ni caractère caché) ; les autres n'ont pas de bouton.
- Échap, la croix et un clic sur le fond ferment.
