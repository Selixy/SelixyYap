use selixyyap_core::chat::Nameplate;

pub const PLATE_REST: f32 = 0.2;
pub const PLATE_STRENGTH: (f32, f32) = (0.6, 0.9);
pub const PLATE_ACCOUNT_STRENGTH: (f32, f32) = (0.4, 0.6);

pub fn plate_color(plate: &Nameplate, dark: bool) -> Option<u32> {
    plate.colors.map(|[night, day]| if dark { night } else { day })
}

pub fn plate_ramp(end: f32) -> [(f32, f32); 4] {
    [(0.0, 0.0), (0.2, 0.08), (0.5, 0.08), (1.0, end)]
}

pub fn account_ramp() -> [(f32, f32); 2] {
    [(0.0, 0.1), (1.0, 0.4)]
}

pub fn plate_end(pointed: bool, selected: bool) -> f32 {
    if selected {
        0.5
    } else if pointed {
        0.3
    } else {
        PLATE_REST
    }
}
