# `mutual_friends.rs`

La liste `mutual_friends` d'un profil, rangée comme le client web : par nom
d'utilisateur en minuscules, et non par nom affiché (règle lue dans son code).

Le web retrie ensuite l'onglet par affinité décroissante
(`communicationProbability`), les personnes sans affinité restant dans l'ordre
des noms d'utilisateur. SelixyYap ne lit pas les affinités : ce second tri
manque.
