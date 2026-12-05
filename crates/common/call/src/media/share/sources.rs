use selixyyap_core::{
    stream_worker::{self, Shareable, Source},
    voice::{Command, Resolution, StreamQuality},
};

pub const FRAME_RATES: [u32; 3] = [15, 30, 60];
pub const RESOLUTIONS: [Resolution; 3] = [Resolution::P720, Resolution::P1080, Resolution::Source];

#[derive(Default)]
pub struct Sources {
    pub screens: Vec<String>,
    pub windows: Vec<String>,
    pub cameras: Vec<String>,
    pub sources: Vec<Source>,
    pub dialog: bool,
}

impl Sources {
    pub fn sort(listing: &[Shareable], dialog: bool) -> Self {
        let (mut screens, mut windows, mut cameras) = (vec![], vec![], vec![]);
        for listed in listing {
            match listed.source {
                Source::Display(_) => screens.push(listed),
                Source::Camera(_) => cameras.push(listed),
                _ => windows.push(listed),
            }
        }
        let sources = screens
            .iter()
            .chain(&windows)
            .map(|listed| listed.source.clone())
            .chain(dialog.then_some(Source::Screen))
            .chain(cameras.iter().map(|listed| listed.source.clone()))
            .collect();
        let titles = |listed: &[&Shareable]| {
            listed
                .iter()
                .map(|listed| listed.title.clone())
                .collect::<Vec<_>>()
        };
        Self {
            screens: titles(&screens),
            windows: titles(&windows),
            cameras: titles(&cameras),
            sources,
            dialog,
        }
    }

    pub fn displays(&self) -> Vec<u64> {
        self.sources
            .iter()
            .filter_map(|source| match source {
                Source::Display(id) => Some(*id),
                _ => None,
            })
            .collect()
    }

    pub fn dialog_alone(&self, switching: bool) -> bool {
        let listed = self.screens.len() + self.windows.len() + self.cameras.len();
        dialog_alone(switching, self.dialog, listed)
    }
}

pub fn dialog_alone(switching: bool, dialog: bool, listed: usize) -> bool {
    switching && dialog && listed == 0
}

pub fn go_live(picked: Option<Source>, switching: bool, quality: StreamQuality) -> Command {
    if switching {
        if let Some(picked) = picked {
            stream_worker::pick(picked);
        }
        Command::SwitchLive
    } else {
        stream_worker::pick(picked.unwrap_or(Source::Screen));
        Command::GoLive(quality)
    }
}
