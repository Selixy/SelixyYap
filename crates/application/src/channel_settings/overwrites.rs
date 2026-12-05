use selixyyap_model::chat::{ChannelOverwrite, OverwriteChange, RoleMember};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverwriteState {
    Deny,
    Neutral,
    Allow,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OverwriteConfirm {
    Remove(String),
    Sync,
    DenySelf(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OverwriteRules {
    pub me: String,
    pub all: bool,
    pub granted: bool,
    pub held: u64,
}

impl OverwriteRules {
    pub fn locked(&self, bit: u32) -> bool {
        if self.all || self.granted {
            return false;
        }
        bit == super::MANAGE_ROLES || self.held & (1 << bit) == 0
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AddOverwrite {
    pub query: String,
    pub found: Vec<RoleMember>,
}

#[derive(Clone, Debug)]
pub struct Overwrites {
    pub everyone: String,
    seen: Vec<ChannelOverwrite>,
    pub original: Vec<ChannelOverwrite>,
    pub edits: Vec<ChannelOverwrite>,
    pub selected: String,
    pub names: Vec<RoleMember>,
    asked: Vec<String>,
    pub adding: Option<AddOverwrite>,
    pub confirm: Option<OverwriteConfirm>,
    pub pending: Option<OverwriteChange>,
}

impl Overwrites {
    pub fn new(original: Vec<ChannelOverwrite>, everyone: String) -> Self {
        Self {
            selected: everyone.clone(),
            everyone,
            seen: original.clone(),
            original,
            edits: vec![],
            names: vec![],
            asked: vec![],
            adding: None,
            confirm: None,
            pending: None,
        }
    }

    pub fn is_everyone(&self, overwrite: &ChannelOverwrite) -> bool {
        !overwrite.member && overwrite.id == self.everyone
    }

    pub fn draft(&self) -> Vec<ChannelOverwrite> {
        let mut draft = self.original.clone();
        for edit in &self.edits {
            match draft.iter_mut().find(|known| known.id == edit.id) {
                Some(known) => *known = edit.clone(),
                None => draft.push(edit.clone()),
            }
        }
        draft
    }

    pub fn has(&self, id: &str) -> bool {
        self.original
            .iter()
            .chain(&self.edits)
            .any(|known| known.id == id)
    }

    pub fn shown(&self) -> ChannelOverwrite {
        self.overwrite(&self.selected)
    }

    fn overwrite(&self, id: &str) -> ChannelOverwrite {
        self.edits
            .iter()
            .chain(&self.original)
            .find(|known| known.id == id)
            .cloned()
            .unwrap_or_else(|| ChannelOverwrite {
                id: id.to_owned(),
                ..Default::default()
            })
    }

    pub fn with(
        &self,
        overwrite: &ChannelOverwrite,
        bit: u32,
        state: OverwriteState,
    ) -> ChannelOverwrite {
        let flag = 1u64 << bit;
        let mut changed = overwrite.clone();
        changed.allow &= !flag;
        changed.deny &= !flag;
        match state {
            OverwriteState::Allow => changed.allow |= flag,
            OverwriteState::Deny => changed.deny |= flag,
            OverwriteState::Neutral => {}
        }
        changed
    }

    pub fn state(overwrite: &ChannelOverwrite, bit: u32) -> OverwriteState {
        let flag = 1u64 << bit;
        if overwrite.allow & flag != 0 {
            OverwriteState::Allow
        } else if overwrite.deny & flag != 0 {
            OverwriteState::Deny
        } else {
            OverwriteState::Neutral
        }
    }

    pub fn edit(&mut self, changed: ChannelOverwrite) {
        self.edits.retain(|known| known.id != changed.id);
        let original = self.original.iter().find(|known| known.id == changed.id);
        let same = match original {
            Some(original) => *original == changed,
            None => self.is_everyone(&changed) && changed.allow == 0 && changed.deny == 0,
        };
        if !same {
            self.edits.push(changed);
        }
    }

    pub fn changed(&self) -> bool {
        !self.edits.is_empty()
    }

    pub fn to_save(&self, me: &str) -> Vec<ChannelOverwrite> {
        let mut edits = self.edits.clone();
        edits.sort_by_key(|edit| {
            let (allow, deny) = self
                .original
                .iter()
                .find(|known| known.id == edit.id)
                .map_or((0, 0), |known| (known.allow, known.deny));
            if edit.deny & !deny == 0 && allow & !edit.allow == 0 {
                0
            } else if edit.member && edit.id == me {
                1
            } else if self.is_everyone(edit) {
                3
            } else {
                2
            }
        });
        edits
    }

    pub fn undo(&mut self) {
        self.edits.clear();
        if !self.has(&self.selected) {
            self.selected = self.everyone.clone();
        }
    }

    pub fn private(&self, access: u64) -> bool {
        self.overwrite(&self.everyone).deny & access == access
    }

    pub fn make_private(&mut self, on: bool, access: u64, rules: &OverwriteRules) {
        let mut everyone = self.overwrite(&self.everyone);
        everyone.member = false;
        everyone.allow &= !access;
        if on {
            everyone.deny |= access;
        } else {
            everyone.deny &= !access;
        }
        self.edit(everyone);
        if on && !rules.all {
            let mut mine = self.overwrite(&rules.me);
            mine.member = true;
            mine.allow |= access;
            mine.deny &= !access;
            self.edit(mine);
        }
    }

    pub fn follow(&mut self, overwrites: Vec<ChannelOverwrite>) {
        if overwrites == self.seen {
            return;
        }
        self.seen = overwrites.clone();
        self.original = overwrites;
        let edits = std::mem::take(&mut self.edits);
        for edit in edits {
            self.edit(edit);
        }
        if !self.has(&self.selected) && self.pending.is_none() {
            self.selected = self.everyone.clone();
        }
    }

    pub fn took(&mut self, change: OverwriteChange) {
        match change {
            OverwriteChange::Put(put) => {
                for overwrite in put {
                    self.edits.retain(|known| known.id != overwrite.id);
                    match self
                        .original
                        .iter_mut()
                        .find(|known| known.id == overwrite.id)
                    {
                        Some(known) => *known = overwrite,
                        None => self.original.push(overwrite),
                    }
                }
            }
            OverwriteChange::Delete(id) => {
                self.original.retain(|known| known.id != id);
                self.edits.retain(|known| known.id != id);
                if self.selected == id {
                    self.selected = self.everyone.clone();
                }
            }
            OverwriteChange::Sync(overwrites) => {
                self.original = overwrites;
                self.edits.clear();
                if !self.has(&self.selected) {
                    self.selected = self.everyone.clone();
                }
            }
        }
    }

    pub fn unnamed(&mut self) -> Vec<String> {
        let unnamed: Vec<String> = self
            .original
            .iter()
            .chain(&self.edits)
            .filter(|known| known.member)
            .map(|known| known.id.clone())
            .filter(|id| {
                !self.names.iter().any(|known| known.id == *id) && !self.asked.contains(id)
            })
            .collect();
        self.asked.extend(unnamed.iter().cloned());
        unnamed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn overwrite(id: &str, member: bool, allow: u64, deny: u64) -> ChannelOverwrite {
        ChannelOverwrite {
            id: id.into(),
            member,
            allow,
            deny,
        }
    }

    #[test]
    fn a_change_back_to_discords_leaves_the_draft_unchanged() {
        let mut page = Overwrites::new(vec![overwrite("20", false, 1 << 11, 0)], "10".into());
        page.selected = "20".into();
        let denied = page.with(&page.shown(), 11, OverwriteState::Deny);
        assert_eq!((denied.allow, denied.deny), (0, 1 << 11));
        page.edit(denied);
        assert!(page.changed());
        let back = page.with(&page.shown(), 11, OverwriteState::Allow);
        page.edit(back);
        assert!(!page.changed());
        page.selected = "10".into();
        let neutral = page.with(&page.shown(), 11, OverwriteState::Neutral);
        page.edit(neutral);
        assert!(!page.changed());
    }

    #[test]
    fn private_denies_everyone_access_and_keeps_it_for_this_account() {
        let mut page = Overwrites::new(vec![], "10".into());
        let rules = OverwriteRules {
            me: "1".into(),
            ..Default::default()
        };
        let access = (1 << 10) | (1 << 20);
        page.make_private(true, access, &rules);
        assert!(page.private(access));
        assert_eq!(
            page.draft(),
            [
                overwrite("10", false, 0, access),
                overwrite("1", true, access, 0)
            ]
        );
        page.make_private(false, access, &rules);
        assert!(!page.private(access));
        assert_eq!(page.edits, [overwrite("1", true, access, 0)]);
    }

    #[test]
    fn an_older_snapshot_doesnt_undo_what_discord_took() {
        let before = vec![overwrite("20", false, 0, 0)];
        let mut page = Overwrites::new(before.clone(), "10".into());
        page.selected = "20".into();
        let allowed = page.with(&page.shown(), 11, OverwriteState::Allow);
        page.edit(allowed.clone());
        page.took(OverwriteChange::Put(page.edits.clone()));
        assert!(!page.changed());
        page.follow(before);
        assert_eq!(
            page.original,
            std::slice::from_ref(&allowed),
            "the same snapshot as before"
        );
        let elsewhere = overwrite("20", false, 0, 1 << 11);
        page.follow(vec![elsewhere.clone()]);
        assert_eq!(page.original, [elsewhere]);
    }

    #[test]
    fn locks_follow_discords_rules() {
        let held = OverwriteRules {
            held: 1 << 11,
            ..Default::default()
        };
        assert!(!held.locked(11) && held.locked(13) && held.locked(28));
        let granted = OverwriteRules {
            granted: true,
            ..held
        };
        assert!(!granted.locked(13) && !granted.locked(28));
    }
}
