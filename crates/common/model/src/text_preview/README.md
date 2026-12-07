# text_preview

L'aperçu d'un fichier texte joint, selon les règles du client web.

## Qui fait quoi

- `names/` : quels noms ont un aperçu (`previewable`) ou sont du Markdown
  (`markdown_name`), d'après la liste d'extensions du client web.
- `preview.rs` : `TextState`, l'état porté par une pièce jointe, et
  `TextPreview`, le début du fichier et le nombre d'octets non téléchargés.
- `excerpt.rs` : les lignes montrées, replié (6) ou déplié (100).
- `tests/` : les tests de ces règles.

## Pourquoi

- Un titre ou une liste ferme le paragraphe sans ligne vide, comme sur le web.
- L'extension compte telle qu'écrite : le client web distingue les majuscules.
- Le début se décode avec le charset du `content-type`, sinon en UTF-8.
- Un début coupé perd son dernier caractère, qui peut être incomplet.
- Les caractères de contrôle et d'écriture bidirectionnelle sont retirés.
