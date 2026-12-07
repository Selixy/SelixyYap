use gpui::{Hsla, black, white};

use crate::{Theme, color, metrics};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonKind {
    #[default]
    Primary,
    Secondary,
    Danger,
    SecondaryDanger,
    Overlay,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    Xs,
    Sm,
    #[default]
    Md,
    Lg,
}

pub(super) struct ButtonColors {
    pub rest: Hsla,
    pub hover: Hsla,
    pub ink: Hsla,
}

impl ButtonKind {
    pub(super) fn colors(self, theme: &Theme) -> ButtonColors {
        if self == Self::Overlay {
            return ButtonColors {
                rest: white(),
                hover: white(),
                ink: black(),
            };
        }
        let (rest, hover, ink) = match self {
            Self::Primary | Self::Overlay => (theme.accent, theme.accent_hover, theme.on_accent),
            Self::Secondary => (theme.button_default, theme.button_default_hover, theme.text),
            Self::Danger => (theme.danger, theme.danger_hover, theme.on_danger),
            Self::SecondaryDanger => (
                theme.button_default,
                theme.button_default_hover,
                theme.danger,
            ),
        };
        ButtonColors {
            rest: color(rest),
            hover: color(hover),
            ink: color(ink),
        }
    }
}

impl ButtonSize {
    pub(super) fn height(self) -> f32 {
        match self {
            Self::Xs => metrics::BUTTON_XS,
            Self::Sm => metrics::BUTTON_SM,
            Self::Md | Self::Lg => metrics::BUTTON_MD,
        }
    }

    pub(super) fn padding(self) -> f32 {
        match self {
            Self::Xs => metrics::SPACE_XS,
            Self::Sm => metrics::SPACE_SM,
            Self::Md => metrics::SPACE_MD,
            Self::Lg => metrics::BUTTON_LG_PADDING,
        }
    }

    pub(super) fn text(self) -> (f32, f32) {
        match self {
            Self::Md | Self::Lg => (metrics::TEXT_SIZE, metrics::NAV_LINE_HEIGHT),
            _ => (metrics::SMALL_TEXT_SIZE, metrics::SMALL_LINE_HEIGHT),
        }
    }

    pub(super) fn radius(self) -> f32 {
        match self {
            Self::Xs => metrics::RADIUS_XS,
            Self::Sm | Self::Md | Self::Lg => metrics::RADIUS_SM,
        }
    }

    pub(super) fn icon(self) -> f32 {
        match self {
            Self::Xs => metrics::ICON_SMALL,
            Self::Sm => metrics::ICON_MEDIUM,
            Self::Md | Self::Lg => metrics::ICON,
        }
    }
}
