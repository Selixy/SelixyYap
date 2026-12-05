# selixyyap-instance

Le démarrage commun au programme (`selixyyap`) : les préparatifs et un seul client par dossier de données.

## Qui fait quoi

- `src/prepare/` : l'identifiant de l'application, le réglage mémoire, le journal et le processus de diffusion.
- `src/claim/` : la prise du dossier de données.
- `src/listen/` : l'écoute des démarrages suivants.
- `src/activate/` : la remise en avant d'une fenêtre sur Wayland.

## Features

- `window` : `claim`, `listen` et `activate`, ce dont un programme avec une fenêtre a besoin.
- `discord` : `stream_worker`.

## Utilisation

- `claim` prend le dossier et passe la main à l'instance déjà ouverte ; `selixyyap` s'en sert pour remettre un démarrage à l'instance qui tient le dossier.
- `claim_only` prend le dossier et refuse de démarrer quand il est tenu : c'est ce que la fenêtre GPUI utilise au démarrage.
- Le verrou dure tant que l'`Instance` rendue vit.
