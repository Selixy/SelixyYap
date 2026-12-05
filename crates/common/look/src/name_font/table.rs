// La police de chaque `font_id` d'un style de pseudo, comme le client Discord :
// sa famille, la graisse de sa seule face et les octets de son fichier.

#[derive(Clone, Copy)]
pub struct NameFace {
    pub family: &'static str,
    pub weight: u16,
    pub bytes: &'static [u8],
}

const PLAIN: u16 = 400;
pub(super) const SPACELESS: &str = "Journal";

macro_rules! face {
    ($family:expr, $weight:expr, $file:literal) => {
        NameFace {
            family: $family,
            weight: $weight,
            bytes: include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../assets/fonts/",
                $file
            )),
        }
    };
}

static FACES: [(u8, NameFace); 11] = [
    (3, face!("Sakura", PLAIN, "DisplayName-Sakura.ttf")),
    (4, face!("Jellybean", PLAIN, "DisplayName-Jellybean.ttf")),
    (6, face!("Modern", 500, "DisplayName-Modern.ttf")),
    (7, face!("Néo-castel", PLAIN, "DisplayName-Medieval.otf")),
    (8, face!("8Bit", 500, "DisplayName-8Bit.ttf")),
    (10, face!("Sinistre", 548, "DisplayName-Vampyre.ttf")),
    (12, face!("Tempo", 600, "DisplayName-Tempo.ttf")),
    (13, face!("Monkey Bars", 700, "DisplayName-MonkeyBars.ttf")),
    (14, face!("Mainframe", 700, "DisplayName-Mainframe.ttf")),
    (15, face!("Headbang", PLAIN, "DisplayName-Headbang.ttf")),
    (16, face!(SPACELESS, 700, "DisplayName-Journal.ttf")),
];

pub fn name_face(font: u8) -> Option<NameFace> {
    FACES
        .iter()
        .find(|(id, _)| *id == font)
        .map(|(_, face)| *face)
}
