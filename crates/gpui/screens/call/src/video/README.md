# video

- `buffer.rs` : les tampons des caméras, remis à GPUI sans copie (rouge et bleu échangés sur place).
- `source.rs` : `Source`, une caméra (`Feed`) ou un partage (`Frames`, une copie par image).
- `screens.rs` : `Screens`, les images en vue ; ce qui sort de la vue n'est plus décodé et quitte la
  mémoire graphique.
