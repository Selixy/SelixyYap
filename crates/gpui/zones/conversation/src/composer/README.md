# composer

La zone d'écriture sous les messages.

## Qui fait quoi

- `state/` : `Composer`, ce qu'il montre, le brouillon et les touches.
- `view/` : le dessin.
- `files/` : le bouton « + », son menu et les fichiers en attente.
- `suggest/` : les propositions pendant la frappe et la commande en cours d'écriture.

## Comment

Chaque frappe envoie `SetDraft`, Entrée envoie `Send`, Maj+Entrée va à la ligne, Échap annule la réponse.
Un second `Composer` (`Composer::inline`), posé dans le message modifié, envoie `SetEditText`, `SaveEdit` et
`CancelEdit`.
`Send` emporte les fichiers en attente.
Les propositions ouvertes prennent haut, bas, Entrée, Tab et Échap avant le champ. Pendant
une commande, Tab passe à l'option suivante, Entrée demande le fichier manquant, Échap ou
effacer dans une première option vide la quitte. Haut dans un champ vide modifie le dernier
message. Ctrl+E ouvre les emojis, Ctrl+G les GIF. Échap ferme le menu du « + » ouvert.
