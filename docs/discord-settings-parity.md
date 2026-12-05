# Parité avec les paramètres de Discord

Inventaire comparé des paramètres utilisateur et de l'éditeur de profil de
Discord (client web, build `web.bb7e22d7f6985781`, novembre 2026) et de
SelixyYap. Les intitulés français sont ceux des fichiers de traduction de
Discord (messages « fr » du client), sans reformulation. Discord tutoie : les
textes de SelixyYap reprennent ce registre dans ces pages.

## Source

Le client web de Discord déclare les paramètres comme un registre :
chaque entrée (`S.X.*`) est une section, un élément de barre latérale, un
panneau, une catégorie ou un réglage, avec son titre et la liste de ses
enfants (`buildLayout`). L'ordre de la barre latérale est celui de la
racine `Hr({buildLayout: [...]})`. Les titres sont des clés de messages
(`intl.string(t.xxxx)`) résolues dans la traduction française.

## Barre latérale de Discord

En tête : la carte du compte (avatar, nom, « Modifier les profils »), qui
ouvre l'éditeur de profil. Puis, dans l'ordre :

| Groupe | Élément | Panneau, ses catégories |
| --- | --- | --- |
| Général | Compte | Infos du compte ; Mot de passe et sécurité ; Statut du compte ; Compte (Désactive ton compte, Ferme ton compte) |
| Général | Données et confidentialité | Comment Discord utilise mes données ; Confidentialité du profil ; Chiffrement de bout en bout vocal |
| Général | Permissions de messagerie | Filtres de contenu ; Filtres de spam ; Permissions de messages privés (MP) ; Permissions des demandes d'ami ; Messagerie dans les jeux connectés ; Ignorer et bloquer |
| Général | Notifications | Vue d'ensemble ; Sons ; Badges ; E-mail ; Avancés |
| Facturation | Nitro | |
| Facturation | Boost de serveur | |
| Facturation | Abonnements | |
| Facturation | Inventaire des cadeaux | |
| Facturation | Facturation | |
| Expérience | Voix & Vidéo | Voix ; Profil d'entrée audio ; Caméra ; Streaming ; Sons ; Soundboard ; Avancé |
| Expérience | Apparence | Thème ; Icône de l'appli ; Messages ; Boîte de discussion ; Rechercher ; Mode streamer ; Avancés |
| Expérience | Accessibilité | Lisibilité du texte ; Densité visuelle ; Couleur et contraste ; Mouvement réduit ; Audio et lecteur d'écran |
| Expérience | Mode festif | (visible seulement par intermittence) |
| Expérience | Système | Général ; Raccourcis clavier personnalisés ; Raccourcis clavier par défaut ; Assistant Système ; Avancés |
| Expérience | Langue et heure | Langue, format de l'heure |
| Jeux et applications | Jeux enregistrés | Jeu actuel ; Jeux ajoutés |
| Jeux et applications | Confidentialité des activités | Quelle activité je partage ; Où je partage l'activité |
| Jeux et applications | Clips | Capture de clips ; réglages de capture ; stockage |
| Jeux et applications | Overlay en jeu | Overlay, général, widgets, widget vocal, notifications |
| Jeux et applications | Applications connectées | Connexions ; Applications autorisées |
| Réservé au personnel | (équipe Discord) | |
| Autre | Développeur | (mode développeur) |
| Autre | Déconnexion | |

Chaque panneau est une colonne de catégories, chacune avec son titre.
Un réglage avec un état s'affiche en interrupteur, en liste, en curseur ou en
champ de choix ; certains regroupent leurs réglages rares dans un accordéon
« Avancés ».

## SelixyYap aujourd'hui

Barre latérale (carte du compte « Modifier les profils », recherche),
dans l'ordre de Discord, groupes compris :

| Groupe | Élément | Catégories de la page |
| --- | --- | --- |
| Général | Compte | Infos du compte (carte du compte, statut personnalisé, reconnexion, Déconnexion) ; autres messageries |
| Général | Permissions de messagerie | Filtres de spam ; Permissions de messages privés (MP) ; Permissions des demandes d'ami ; Ignorer et bloquer |
| Général | Notifications | Vue d'ensemble (notifications du bureau, contenu, clignotement) ; Sons ; Badges (pastille de la zone de notification) ; Avancés (délai des notifications mobiles, avec un compte Discord) |
| Expérience | Voix & Vidéo | Voix ; Profil d'entrée audio ; Caméra ; Streaming (aperçus) ; Sons ; Soundboard |
| Expérience | Apparence | Thème (thèmes standard de Discord, dégradés, thème personnalisé) ; thèmes propres à SelixyYap ; Messages |
| Expérience | Accessibilité | Lisibilité du texte ; Densité visuelle ; Mouvement réduit |
| Expérience | Système | Général ; Raccourcis clavier personnalisés ; Raccourcis clavier par défaut ; Avancés |
| Expérience | Langue et heure | Langue ; Format de l'heure |
| Jeux et applications | Jeux enregistrés | Jeu actuel ; Jeux ajoutés |
| Jeux et applications | Confidentialité des activités | Quelle activité je partage ; Où je partage l'activité |
| Autre | Plugins, Discord, À propos | Propres à SelixyYap |
| Autre | Développeur | Developer Mode |
| (dernière ligne) | Déconnexion | |

Éditeur de profil : barre d'enregistrement de Discord (« N'oublie pas de
sauvegarder tes modifications ! », « Réinitialiser », « Enregistrer »),
colonne de styles dans l'ordre de Discord (Plaque nominative, Avatar et
décoration, Style du pseudonyme, Thème et bannière, Effet de profil et
cadre), « Masquer les styles » et « Afficher les styles », aperçu à droite
avec ses onglets, intitulés français de Discord.

Écarts restants de l'éditeur : le sélecteur « Sélectionner un profil »
(Profil principal et serveurs, dans l'éditeur lui-même) n'existe pas, on
ouvre l'éditeur du profil voulu ; « Surprends-moi ! », l'aperçu Nitro et
les boutons de changement d'effet et de cadre dépendent de la boutique.

## Correspondance et écarts

| Discord | SelixyYap | État |
| --- | --- | --- |
| Compte | Compte (Infos du compte) | Existe, sans les catégories de Discord (e-mail, mot de passe, MFA, appareils, statut du compte, désactivation et suppression : fonctions du compte Discord que SelixyYap n'a pas) |
| Données et confidentialité | | Manque : fonctions absentes |
| Permissions de messagerie | Permissions de messagerie | Partiel : filtres de spam, permissions de MP (tous les serveurs ou un serveur, demandes de message), permissions des demandes d'ami, comptes bloqués et ignorés, tous lus et écrits sur le compte ; manquent les filtres de contenu (SelixyYap n'affiche pas de médias floutés), la messagerie dans les jeux connectés (pas de SDK social), les messages personnalisés des demandes d'ami, les alertes de MP et les avis de tuteur ou de groupe d'âge (ni le lien de tuteur ni les défauts régionaux ne sont lus) |
| Notifications | Notifications (Vue d'ensemble, Sons, Badges, Avancés) | Partiel : le délai des notifications mobiles est le délai d'inactivité du compte ; manquent le mode Concentration, le pack de sons de fête, les réglages /tts et l'e-mail |
| Nitro, Boost de serveur, Abonnements, Inventaire des cadeaux, Facturation | | Manque : paiement et abonnements ne sont pas des fonctions de SelixyYap |
| Voix & Vidéo | Voix, Profil d'entrée audio, Caméra, Streaming (aperçus), Sons, Soundboard | Existe ; manquent : sensibilité automatique, annulation d'écho de Discord (SelixyYap a une réduction de l'écho de la pièce, à part), contrôle d'atténuation, qualité de stream, sous-système audio, OpenH264 et diagnostics (avancé), arrière-plan vidéo, sons d'entrée personnalisés, Salle commune |
| Apparence | Thème, thèmes propres à SelixyYap, Messages | Partiel : le thème de Discord (thèmes standard, dégradés avec un cadenas sans Nitro et un aperçu non enregistré, thème personnalisé) se lit et s'écrit sur le compte ; thèmes propres à SelixyYap à part ; icône de l'appli, boîte de discussion, recherche, mode streamer manquent |
| Accessibilité | Lisibilité du texte, Densité visuelle, Mouvement réduit | Partiel : taille du texte, soulignement des liens, espacement des groupes de messages, zoom, Mouvement réduit et lecture des GIF, émojis et autocollants (compte) existent ; densité de l'interface, affichage compact, couleur et contraste, audio et lecteur d'écran manquent |
| Mode festif | | Manque : fonction absente |
| Système | Général (ouverture au démarrage, barre des tâches, accélération matérielle), Raccourcis clavier personnalisés (avec l'interrupteur de chaque raccourci ; seules les six actions de la voix existent), Raccourcis clavier par défaut (ceux que SelixyYap honore), Avancés | Existe ; Démarrer en arrière-plan manque : fonction absente ; Avancés ne reprend rien de Discord (Statistiques, suivi des performances, onglets et nouveau formatage manquent : fonctions absentes) et porte les réglages propres à SelixyYap : liens Discord, fenêtres multiples, encodage GPU |
| Langue et heure | Langue, Format de l'heure | Existe ; le format de l'heure (Auto, 12 heures, 24 heures) se lit et s'écrit sur le compte |
| Jeux enregistrés | Jeu actuel, Jeux ajoutés | Existe ; manquent la détection par jeu, le signalement d'une détection fausse et la liste des jeux vus (le client ne garde pas d'historique de jeux) |
| Confidentialité des activités | Confidentialité des activités | Partiel : partager mon activité, la connexion en ligne, le début de stream, où je partage (défaut et serveur par serveur), lus et écrits sur le compte ; manquent le statut personnalisé (réglage sous expérience), la participation aux Activités (SelixyYap n'envoie pas de secrets de partie), la recherche et le tri des serveurs, la fenêtre de confirmation du changement de défaut |
| Clips, Overlay en jeu | | Manque : fonctions absentes |
| Applications connectées | | Manque : connexions et applications autorisées absentes |
| Développeur | Developer Mode | Existe, lu et écrit sur le compte (`appearance.developer_mode`) ; Mode de test d'application manque : fonction absente |
| Déconnexion | Déconnexion (Compte et dernière ligne de la barre latérale) | Existe |
| (sans équivalent) | Plugins, Discord (lier le compte), À propos (version, mises à jour) | Propres à SelixyYap : placés dans le groupe « Autre » |

Les réglages du compte qui partagent un même message des paramètres
utilisateur (`appearance`, `text_and_images`) s'écrivent par une seule file,
qui repart du message tel que Discord l'a envoyé et garde les champs
inconnus : le thème, le Developer Mode, la densité, le format de l'heure, le
filtre de spam et la lecture des images animées ne s'écrasent pas.

## Éditeur de profil

Discord (modale « Modifier les profils », ou panneau « Profils » selon le
déploiement) :

- Onglets : « Profil principal » et « Profils par serveur » ; le second
  porte un sélecteur de serveur.
- Colonne de personnalisation à gauche : « Plaque nominative », « Avatar et
  décoration », « Style du pseudonyme », « Thème et bannière », « Effet de
  profil » ; boutons « Masquer les styles » et « Afficher les styles » ;
  « Réinitialiser ... par défaut » pour chacun.
- Champs : « Pseudonyme » ou « Nom d'affichage », « Pronoms », « Bio » (« À
  propos de moi » pour un profil de serveur), « Tag du serveur », « Couleur
  de bannière », avatar (« Changer d'avatar », « Supprimer l'avatar »),
  bannière (« Changer de bannière »).
- À droite, l'aperçu du profil, avec « Membre depuis », « Connexions » et la
  note.
- Pied : « Enregistrer les modifications », « Réinitialiser ».

SelixyYap a déjà cette structure (colonne de styles avec les mêmes cinq
groupes, champs, aperçu à droite avec ses onglets Board, Activity, Wishlist).
Les écarts portent sur les intitulés français (registre « vous », mots
différents) : corrigés avec ceux de Discord.

Manque, faute de fonction : badges personnalisables, widgets en direct de
l'aperçu pour d'autres comptes, thèmes de profil Nitro vendus à l'unité.

## Réglages dont SelixyYap n'a pas la fonction

Non simulés, absents de la barre latérale :

- Compte : e-mail, téléphone, mot de passe, authentification multi-facteurs,
  appareils connectés, statut du compte, désactivation, suppression.
- Données et confidentialité, Facturation et tous ses éléments, Mode festif,
  Clips, Overlay en jeu, Applications connectées.
- Apparence : icône de l'appli, boîte de discussion, recherche, mode
  streamer.
- Accessibilité : densité de l'interface, affichage compact des messages,
  couleur et contraste, synchronisation du mouvement réduit avec le système,
  durée des notifications, audio et lecteur d'écran.
- Notifications : mode Concentration, pack de sons de fête, réglages /tts,
  e-mail.
- Système : démarrer en arrière-plan, assistant système, mode Jeu ; des
  raccourcis par défaut, ceux dont SelixyYap n'a pas la fonction.
