use selixyyap_core::keybinds::{Watched, modifier};

use super::{Compiled, Matcher};

impl Matcher {
    pub(crate) fn new(watched: &[Watched]) -> Self {
        let mut codes = Vec::new();
        let mut index = |code: u32| match codes.iter().position(|&c| c == code) {
            Some(index) => index,
            None => {
                codes.push(code);
                codes.len() - 1
            }
        };
        let bindings = watched
            .iter()
            .map(|watched| {
                let combination = watched.keys.keys().len() > 1;
                let keys = watched
                    .keys
                    .keys()
                    .iter()
                    .map(|key| match modifier(key.scancode).filter(|_| combination) {
                        Some((left, right, _)) => [index(left), index(right)],
                        None => {
                            let one = index(key.scancode);
                            [one, one]
                        }
                    })
                    .collect();
                Compiled {
                    action: watched.action,
                    keys,
                    active: false,
                    fresh: false,
                }
            })
            .collect();
        let held = vec![false; codes.len()];
        Self {
            codes,
            held,
            bindings,
            holding: [0; 2],
        }
    }

    pub(super) fn position(&self, code: u32) -> Option<usize> {
        self.codes.iter().position(|&c| c == code)
    }

    #[cfg_attr(
        not(windows),
        allow(dead_code, reason = "Windows' keyboard hook calls it")
    )]
    pub(crate) fn bound(&self, code: u32) -> bool {
        self.position(code).is_some()
    }

    #[cfg_attr(
        not(windows),
        allow(dead_code, reason = "Windows' keyboard hook calls it")
    )]
    pub(crate) fn is_held(&self, code: u32) -> bool {
        self.position(code).is_some_and(|index| self.held[index])
    }

    #[cfg_attr(
        not(windows),
        allow(dead_code, reason = "Windows' keyboard hook calls it")
    )]
    pub(crate) fn holding(&self) -> bool {
        self.holding.iter().any(|&count| count > 0)
    }
}
