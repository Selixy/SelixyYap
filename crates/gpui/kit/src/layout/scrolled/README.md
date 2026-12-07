# scrolled

`ScrolledList` : une liste virtuelle (`uniform_list`) avec sa barre de défilement, sans que
l'écran garde de poignée de défilement : elle est tenue par identifiant. La barre par défaut est
`Scrollbar::Auto`, celle de la zone de contenu d'une page de réglages de Discord.

`HuggingList` (`hugging.rs`) : une liste virtuelle à lignes de hauteurs différentes (`list`), qui
prend la hauteur de ses lignes et ne défile que quand la place manque.
