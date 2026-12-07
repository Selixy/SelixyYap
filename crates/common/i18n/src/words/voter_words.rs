use crate::i18n::{self, tr};

pub fn voter_text(names: &[String], count: usize) -> Option<String> {
    let others = count.saturating_sub(names.len());
    let more = || i18n::trn("{n} other", "{n} others", others);
    Some(match (names, others) {
        ([one], 0) => one.clone(),
        ([one], _) => i18n::fill(tr("common.0_and_1"), &[one, &more()]),
        ([one, two], 0) => i18n::fill(tr("common.0_and_1"), &[one, two]),
        ([one, two], _) => i18n::fill(tr("polls.voters_three"), &[one, two, &more()]),
        ([one, two, three], 0) => i18n::fill(tr("polls.voters_three"), &[one, two, three]),
        ([one, two, three, ..], _) => {
            i18n::fill(tr("polls.voters_more"), &[one, two, three, &more()])
        }
        _ => return None,
    })
}
