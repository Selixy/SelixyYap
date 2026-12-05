// Génère ce que le binaire embarque : l'énumération des icônes et le bloc Twemoji.
// Le détail de chaque génération est dans le dossier build/.

#[path = "build/icons.rs"]
mod icons;
#[path = "build/twemoji.rs"]
mod twemoji;

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    icons::generate()?;
    twemoji::generate()
}
