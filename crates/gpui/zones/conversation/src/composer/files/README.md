# files

Les fichiers qui partent avec le prochain message.

## Qui fait quoi

- `state/` : la boîte de fichiers, `Files` et les aperçus.
- `view/` : le bouton « + », son menu et les tuiles en attente.

## Comment

La boîte de fichiers du système envoie `Stage` ; le cœur garde la liste et vérifie les limites
du salon. Chaque tuile retire son fichier (`Unstage`) ou le masque (`ToggleSpoiler`) là où le
salon le permet. Les aperçus se décodent hors du fil de la fenêtre et quittent la mémoire
graphique avec leur fichier.
