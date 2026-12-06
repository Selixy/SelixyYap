# title

`TitleBar` : le lieu ouvert au centre, une fois le compte là ; à droite, la déconnexion du compte puis les boutons de fenêtre.

## Qui fait quoi

- `bar.rs` : la barre ; glisser la déplace, un double clic l'agrandit ou la rétablit, un clic droit
  ouvre le menu de fenêtre du système.
- `place.rs` : l'icône et le nom de la page affichée au centre : le serveur, « Amis » ou les messages privés (logo Discord) ; et `window_title`, le titre de la fenêtre que montrent le sélecteur de fenêtres et la barre des tâches, comme l'appli Discord : « #salon | Serveur », « @personne » en MP, « Amis », sinon « Messages privés » ; `bar.rs` ne le renvoie au système que s'il change.
- `caption.rs` : réduire, agrandir ou rétablir, fermer ; rien quand le système décore la fenêtre.
- `bar.rs` montre aussi le bouton d'aide, qui ouvre le support de Discord, avant les boutons de fenêtre.
- `inbox/` : le bouton de la boîte de réception et le panneau qu'il ouvre dessous.
