use selixyyap_gpui_kit::metrics;

#[derive(Clone, Copy)]
pub struct HeaderShape {
    pub(super) rest: f32,
    pub(super) bubbled: f32,
    pub(super) status_left: f32,
    pub(super) banner: f32,
    pub(super) face: f32,
    pub(super) face_left: f32,
    pub(super) face_top: f32,
}

impl HeaderShape {
    pub const PANEL: Self = Self {
        rest: metrics::PROFILE_HEADER_HEIGHT,
        bubbled: metrics::PROFILE_BUBBLE_HEADER_HEIGHT,
        status_left: metrics::PROFILE_STATUS_LEFT,
        banner: metrics::PROFILE_BANNER_HEIGHT,
        face: metrics::PROFILE_FACE_SIZE,
        face_left: metrics::PROFILE_FACE_LEFT,
        face_top: metrics::PROFILE_BANNER_HEIGHT - metrics::PROFILE_FACE_OVERLAP,
    };
    pub const POPOUT: Self = Self {
        rest: metrics::PROFILE_POPOUT_HEADER_HEIGHT,
        bubbled: metrics::PROFILE_POPOUT_HEADER_HEIGHT,
        status_left: metrics::PROFILE_POPOUT_STATUS_LEFT,
        ..Self::PANEL
    };
    pub const MODAL: Self = Self {
        rest: metrics::PROFILE_MODAL_HEADER,
        bubbled: metrics::PROFILE_MODAL_HEADER,
        status_left: metrics::PROFILE_MODAL_STATUS_LEFT,
        banner: metrics::PROFILE_MODAL_BANNER,
        face: metrics::PROFILE_MODAL_FACE,
        face_left: metrics::PROFILE_MODAL_FACE_LEFT,
        face_top: metrics::PROFILE_MODAL_FACE_TOP,
    };
}
