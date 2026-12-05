// Les mesures de la pastille de statut par taille d'avatar, comme Discord, et
// la place qu'elle prend dans le coin de l'avatar.

use selixyyap_model::chat::Presence;

const SIZES: [(u32, u32, u32, u32); 9] = [
    (16, 6, 2, 0),
    (24, 8, 3, 0),
    (32, 10, 3, 0),
    (40, 12, 4, 0),
    (56, 14, 4, 2),
    (72, 16, 6, 4),
    (96, 20, 8, 6),
    (120, 24, 8, 8),
    (152, 30, 10, 10),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DotFrame {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

pub fn dot_metrics(avatar: u32) -> (u32, u32, u32) {
    let (_, status, stroke, offset) = SIZES
        .iter()
        .rev()
        .find(|(size, ..)| *size <= avatar)
        .copied()
        .unwrap_or(SIZES[0]);
    (status, stroke, offset)
}

pub(super) fn dot_height(presence: Option<Presence>, status: u32) -> u32 {
    if presence == Some(Presence::Mobile) {
        status * 3 / 2
    } else {
        status
    }
}

pub fn dot_frame(avatar: f32, presence: Option<Presence>) -> DotFrame {
    let (status, stroke, offset) = dot_metrics(avatar as u32);
    let height = dot_height(presence, status);
    let reach = avatar - offset as f32;
    DotFrame {
        left: reach - (status + stroke) as f32,
        top: reach - (height + stroke) as f32,
        width: (status + 2 * stroke) as f32,
        height: (height + 2 * stroke) as f32,
    }
}
