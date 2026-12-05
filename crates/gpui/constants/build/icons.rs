use std::{env, error::Error, fmt::Write, fs, path::PathBuf};

const ICONS: &str = "../../common/assets/icons";
const EXTENSION: &str = "svg";

pub fn generate() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed={ICONS}");
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    let output = PathBuf::from(env::var("OUT_DIR")?).join("icons.rs");
    fs::write(output, source(&files(manifest.join(ICONS))?)?)?;
    Ok(())
}

fn files(folder: PathBuf) -> Result<Vec<String>, Box<dyn Error>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.extension().is_some_and(|found| found == EXTENSION)
            && let Some(name) = path.file_stem().and_then(|stem| stem.to_str())
        {
            names.push(name.to_owned());
        }
    }
    names.sort();
    Ok(names)
}

fn variant(name: &str) -> String {
    name.split('-')
        .flat_map(|word| {
            let mut letters = word.chars();
            letters
                .next()
                .map(|first| first.to_ascii_uppercase())
                .into_iter()
                .chain(letters)
        })
        .collect()
}

fn source(names: &[String]) -> Result<String, std::fmt::Error> {
    let mut variants = String::new();
    let mut all = String::new();
    let mut arms = String::new();
    for name in names {
        let variant = variant(name);
        writeln!(variants, "    {variant},")?;
        writeln!(all, "        Self::{variant},")?;
        writeln!(
            arms,
            "            Self::{variant} => (\n                \
             \"icons/{name}.{EXTENSION}\",\n                \
             include_bytes!(concat!(\n                    \
             env!(\"CARGO_MANIFEST_DIR\"),\n                    \
             \"/{ICONS}/{name}.{EXTENSION}\"\n                \
             )),\n            ),"
        )?;
    }
    Ok(format!(
        "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\n\
         pub enum Icon {{\n{variants}}}\n\n\
         impl Icon {{\n    \
         pub const ALL: &[Self] = &[\n{all}    ];\n\n    \
         pub(crate) fn file(self) -> (&'static str, &'static [u8]) {{\n        \
         match self {{\n{arms}        }}\n    }}\n}}\n"
    ))
}
