use selixyyap_core::keybinds::{Action, Binding};

use crate::{Desk, Effect};

#[derive(Clone, Debug)]
pub enum BindingChange {
    Add,
    Remove(usize),
    Action(usize, usize),
    Enable(usize, bool),
}

impl BindingChange {
    pub fn apply(self, keybinds: &mut Vec<Binding>) -> bool {
        match self {
            Self::Add => {
                let id = keybinds.iter().map(|binding| binding.id).max().unwrap_or(0) + 1;
                keybinds.push(Binding {
                    id,
                    action: Action::Unassigned,
                    keys: None,
                    enabled: true,
                });
            }
            Self::Remove(row) => {
                if row >= keybinds.len() {
                    return false;
                }
                keybinds.remove(row);
            }
            Self::Action(row, index) => {
                let (Some(binding), Some(&action)) =
                    (keybinds.get_mut(row), Action::OFFERED.get(index))
                else {
                    return false;
                };
                if binding.action == action {
                    return false;
                }
                binding.action = action;
            }
            Self::Enable(row, on) => {
                let Some(binding) = keybinds.get_mut(row) else {
                    return false;
                };
                binding.enabled = on;
            }
        }
        true
    }
}

impl Desk<'_> {
    pub fn binding(&mut self, change: BindingChange) {
        if !change.apply(&mut self.layout.keybinds) {
            return;
        }
        self.keep("keybinds", &self.layout.keybinds);
        self.tell(Effect::Keybinds);
    }
}
