# `prefetch.rs`

Les tests de `Action::PrefetchHistory` et `Action::PrefetchServer` : une demande
n'part que pour un salon Discord avec des messages à montrer, jamais pour le salon
ouvert, et un serveur demande le salon qui s'ouvre avec lui.
