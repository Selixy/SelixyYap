// Range les images Twemoji de vendor/twemoji/72x72 en un bloc unique et son index trié.
// Le bloc est inclus dans le binaire, les images ne se décodent qu'à l'affichage.

use std::{env, error::Error, fmt::Write, fs, path::PathBuf};

const FOLDER: &str = "../../../vendor/twemoji/72x72";
const EXTENSION: &str = "png";

pub fn generate() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed={FOLDER}");
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    let out = PathBuf::from(env::var("OUT_DIR")?);
    let mut names = Vec::new();
    for entry in fs::read_dir(manifest.join(FOLDER))? {
        let path = entry?.path();
        if path.extension().is_some_and(|found| found == EXTENSION)
            && let Some(name) = path.file_stem().and_then(|stem| stem.to_str())
        {
            names.push((name.to_ascii_lowercase(), path));
        }
    }
    names.sort();
    let mut blob = Vec::new();
    let mut index = String::from("pub(super) static ENTRIES: &[(&str, usize, usize)] = &[\n");
    for (name, path) in &names {
        let bytes = fs::read(path)?;
        writeln!(index, "    ({name:?}, {}, {}),", blob.len(), bytes.len())?;
        blob.extend_from_slice(&bytes);
    }
    index.push_str("];\n");
    fs::write(out.join("twemoji.bin"), blob)?;
    fs::write(out.join("twemoji_index.rs"), index)?;
    Ok(())
}
