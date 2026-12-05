use crate::metrics;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModalSize {
    #[default]
    Small,
    Form,
    Medium,
    Large,
    Search,
}

impl ModalSize {
    pub(in crate::elements::overlay::modal) fn width(self) -> f32 {
        match self {
            Self::Small => metrics::MODAL_SMALL_WIDTH,
            Self::Form => metrics::MODAL_FORM_WIDTH,
            Self::Medium => metrics::MODAL_MEDIUM_WIDTH,
            Self::Large => metrics::MODAL_LARGE_WIDTH,
            Self::Search => metrics::MODAL_SEARCH_WIDTH,
        }
    }
}
