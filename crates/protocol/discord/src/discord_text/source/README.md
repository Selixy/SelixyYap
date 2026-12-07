# source

« Copier le texte » du web copie le contenu tel que Discord l'a envoyé
(`<:Clueless:1266196245962035316>`, `<@!id>`, `<t:…>`).

- `kept.rs` : `kept_source` garde ce contenu dans `ChatMessage::source`
  seulement quand le texte affiché en diffère : un message sans balise ne paie
  pas une seconde chaîne.
- `tests.rs` : ce qui est gardé.
