# desktop

`Desktop`, ce que le programme fait avec le système hors de la fenêtre. L'aperçu ne l'installe pas.

## Qui fait quoi

- `model.rs` : `Desktop`, `Start`, `Heard` (ce qui arrive des autres fils) et `Running`, le global
  qui le garde.
- `install.rs` : `install`, qui démarre l'icône, les notifications et l'écoute des démarrages, et
  suit la session. La sonnerie n'est tenue ici que fenêtre fermée : ouverte, elle est à l'écran
  des appels.
- `heard.rs` : le choix dans l'icône, une notification cliquée, un démarrage suivant, un raccourci.
- `show.rs` : le démarrage (en arrière-plan ou avec la fenêtre), la fenêtre ouverte ou ramenée
  devant, le lien en attente et ce qui suit chaque changement de la session.
