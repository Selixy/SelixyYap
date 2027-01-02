# messenger

Le compte d'une messagerie, sous la ligne de son plugin quand il est allumé. Les textes et le parcours sont ceux du bloc « Autres messageries » de l'ancienne fenêtre.

- `account.rs` : `account`, l'état et ses boutons (« Relier », « Annuler », « Recharger les conversations », « Délier »), puis ce que le réseau demande.
- `ask.rs` : l'avertissement de risque, le code à scanner, et le champ d'une question (code, identifiant et mot de passe, cookies, code PIN).
- `form.rs` : `LinkForm`, les deux champs et le code QR affiché, calculé une fois par code reçu.
- `answer.rs` : quand une réponse est complète (six chiffres pour un code PIN), et son envoi ; les champs se vident aussitôt.

Une seule question est ouverte à la fois : les deux champs servent à toutes les messageries.
