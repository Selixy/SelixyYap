# frame

La colonne de navigation des réglages, telle que le client Discord la montre.

## Qui fait quoi

- `groups.rs` : les groupes, sections et sous-sections, filtrés par la recherche.
- `header.rs` : l'avatar et le nom du compte, avec « Modifier les profils ».
- `search.rs` : le champ de recherche des sections.
- `logout.rs` : la Déconnexion. `logout_entry` donne l'entrée que le web range dans le dernier groupe, sous Développeur : une entrée rouge (`danger`) avec l'icône `settings-logout`. La recherche la filtre sur son libellé comme les sections (supposé : non vérifié sur le web). `logout_dialog` ouvre la boîte de confirmation du web (`Confirm::answered`) : « Annuler », Échap, la croix ou un clic sur le fond la ferment ; seule « Déconnexion » envoie `Action::Logout`.
- `footer.rs` : `nav_footer`, le pied de la colonne, au bout de la liste qui défile (24 px sous le
  dernier groupe, comme le `gap` de `navScroller_cR4ic2`) : « stable » et le numéro de build du
  client que SelixyYap présente à Discord (`client::build_number`, le même que le web affiche), suivis
  du hachage entre parenthèses quand la page du web a été lue (`version_hash`), puis « Politique de Confidentialité •
  Conditions d'utilisation • Plus » en 10 px sur des lignes de 16 px, coupé mot à mot comme le
  texte du web. Les deux liens ouvrent discord.com/privacy et discord.com/terms ; « Plus » ouvre
  le menu du web (Nouveautés, Remerciements, Assistance). Nouveautés et Remerciements ouvrent sur
  le web des fenêtres de Discord que SelixyYap n'a pas : ils sont grisés ; Assistance ouvre
  support.discord.com.
