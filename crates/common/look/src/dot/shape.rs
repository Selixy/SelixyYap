// La forme de la pastille de chaque présence : des rectangles arrondis à poser
// dans l'ordre, du plus bas au plus haut, depuis le coin de son anneau.

use selixyyap_model::chat::Presence;

use super::metrics::{dot_height, dot_metrics};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DotInk {
    Ground,
    Live,
    Idle,
    Busy,
    Faint,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DotPart {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    pub radius: f32,
    pub ink: DotInk,
}

fn part(left: f32, top: f32, width: f32, height: f32, radius: f32, ink: DotInk) -> DotPart {
    DotPart {
        left,
        top,
        width,
        height,
        radius,
        ink,
    }
}

fn disc(left: f32, top: f32, side: f32, ink: DotInk) -> DotPart {
    part(left, top, side, side, side / 2.0, ink)
}

fn phone(s: f32, k: f32, outer: f32) -> Vec<DotPart> {
    let (side, screen) = (s + 2.0 * k, s * 0.75);
    vec![
        part(0.0, 0.0, side, outer, outer * 0.2, DotInk::Ground),
        part(k, k, s, s * 1.5, s * 0.1875, DotInk::Live),
        part(
            k + s / 8.0,
            k + s / 4.0,
            screen,
            screen,
            0.0,
            DotInk::Ground,
        ),
        disc(k + s * 0.375, k + s * 1.125, s / 4.0, DotInk::Ground),
    ]
}

fn round(presence: Presence, s: f32, k: f32) -> Vec<DotPart> {
    let ring = disc(0.0, 0.0, s + 2.0 * k, DotInk::Ground);
    let dot = |ink| disc(k, k, s, ink);
    match presence {
        Presence::Online | Presence::Mobile => vec![ring, dot(DotInk::Live)],
        Presence::Idle => {
            let moon = disc(k - s / 8.0, k - s / 8.0, s * 0.75, DotInk::Ground);
            vec![ring, dot(DotInk::Idle), moon]
        }
        Presence::DoNotDisturb => {
            let (left, top) = (k + s / 8.0, k + s * 0.375);
            let bar = part(left, top, s * 0.75, s / 4.0, s / 8.0, DotInk::Ground);
            vec![ring, dot(DotInk::Busy), bar]
        }
        Presence::Offline => {
            let hole = disc(k + s / 4.0, k + s / 4.0, s / 2.0, DotInk::Ground);
            vec![ring, dot(DotInk::Faint), hole]
        }
    }
}

pub fn dot_shape(presence: Presence, avatar: u32) -> Vec<DotPart> {
    let (status, stroke, _) = dot_metrics(avatar);
    let (s, k) = (status as f32, stroke as f32);
    if presence == Presence::Mobile {
        let outer = (dot_height(Some(presence), status) + 2 * stroke) as f32;
        return phone(s, k, outer);
    }
    round(presence, s, k)
}
