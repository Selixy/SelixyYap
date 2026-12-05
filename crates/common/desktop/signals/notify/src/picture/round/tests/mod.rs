mod edges;
mod shape;

use super::cut::Round;

fn red(width: u32, height: u32) -> Vec<u8> {
    [200, 30, 40, 255].repeat((width * height) as usize)
}

fn alpha(round: &Round, x: u32, y: u32) -> u8 {
    round.rgba[((y * round.side + x) * 4 + 3) as usize]
}
