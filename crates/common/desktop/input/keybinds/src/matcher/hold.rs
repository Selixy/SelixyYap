use super::{Matcher, Out};

impl Matcher {
    pub(super) fn activate(&mut self, binding: usize, fire: bool, out: Out<'_>) {
        let compiled = &mut self.bindings[binding];
        compiled.active = true;
        match compiled.action.hold_slot() {
            Some(slot) => {
                self.holding[slot] += 1;
                if self.holding[slot] == 1 {
                    out(compiled.action, true);
                }
            }
            None if fire => out(compiled.action, true),
            None => {}
        }
    }

    pub(super) fn deactivate(&mut self, binding: usize, out: Out<'_>) {
        let compiled = &mut self.bindings[binding];
        compiled.active = false;
        if let Some(slot) = compiled.action.hold_slot() {
            self.holding[slot] -= 1;
            if self.holding[slot] == 0 {
                out(compiled.action, false);
            }
        }
    }

    pub(crate) fn release_all(&mut self, out: Out<'_>) {
        self.held.fill(false);
        for binding in 0..self.bindings.len() {
            if self.bindings[binding].active {
                self.deactivate(binding, out);
            }
        }
    }

    #[cfg_attr(
        not(windows),
        allow(dead_code, reason = "Windows' keyboard hook calls it")
    )]
    pub(crate) fn resync(
        &mut self,
        except: Option<u32>,
        is_down: impl Fn(u32) -> bool,
        out: Out<'_>,
    ) {
        for index in 0..self.codes.len() {
            let code = self.codes[index];
            if self.held[index] && Some(code) != except && !is_down(code) {
                self.key(code, false, out);
            }
        }
    }
}
