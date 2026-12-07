# src

- `state.rs` : `WordBubble` suit le champ et demande les mots au plugin, une demande
  par texte ou position du curseur, sur un fil d'arrière-plan ; une réponse dépassée est
  jetée sans être demandée.
- `listen.rs` : la bulle n'observe le champ que tant qu'un plugin offre `words` ; sinon elle
  ne suit rien et `keyed` n'ajoute aucune touche.
- `keys.rs` : Tab prend le mot allumé, Alt+Haut et Alt+Bas tournent, Alt+Gauche et
  Alt+Droite changent de langue s'il y en a plusieurs, Échap ferme. Sans bulle ouverte,
  chaque touche garde son rôle. `keyed` se branche avant les touches du champ ; les listes
  `@ # : /` passent d'abord (`covered`).
- `view.rs` : la bulle, posée par le champ au-dessus du début du mot.

La bulle n'est pas une copie de Discord : elle reprend celle de l'ancienne fenêtre.
