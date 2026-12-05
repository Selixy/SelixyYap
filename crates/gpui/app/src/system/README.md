# system

L'intégration au système de la fenêtre GPUI. Les règles et les appels au système sont ceux de
`crates/common/desktop/`, que la fenêtre lit.

## Qui fait quoi

- `desktop/` : `Desktop`, installé hors aperçu.
- `signals/` : les sons, les notifications, l'image copiée et l'icône de la barre système.
- `window/` : la fermeture et la place de la fenêtre.
- `input/` : les raccourcis globaux, le collage et le dépôt.

## L'aperçu

Avec `--preview`, `install` n'est pas appelé et aucune cible de fichiers n'est posée : rien ne
touche au système, et la place de la fenêtre n'est pas gardée.
