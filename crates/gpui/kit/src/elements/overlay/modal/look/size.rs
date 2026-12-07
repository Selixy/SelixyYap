use crate::metrics;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModalSize {
    #[default]
    Small,
    Confirm,
    Alert,
    Form,
    Medium,
    Profile,
    Search,
    Voters,
    Gift,
}

impl ModalSize {
    pub(in crate::elements::overlay::modal) fn width(self) -> f32 {
        match self {
            Self::Small => metrics::MODAL_SMALL_WIDTH,
            Self::Confirm => metrics::MODAL_CONFIRM_WIDTH,
            Self::Alert => metrics::MODAL_ALERT_WIDTH,
            Self::Form => metrics::MODAL_FORM_WIDTH,
            Self::Medium => metrics::MODAL_MEDIUM_WIDTH,
            Self::Profile => metrics::MODAL_PROFILE_WIDTH,
            Self::Search => metrics::MODAL_SEARCH_WIDTH,
            Self::Voters => metrics::MODAL_VOTERS_WIDTH,
            Self::Gift => metrics::MODAL_GIFT_WIDTH,
        }
    }
}
