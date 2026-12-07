use std::ops::Range;

use crate::i18n::{self, tr};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReactionWords {
    pub text: String,
    pub bold: Vec<Range<usize>>,
}

impl ReactionWords {
    pub fn plain(text: &str) -> Self {
        Self {
            text: text.to_owned(),
            bold: Vec::new(),
        }
    }

    pub fn name(name: &str) -> Self {
        Self {
            text: name.to_owned(),
            bold: vec![0..name.len()],
        }
    }

    fn append(&mut self, other: Self) {
        let shift = self.text.len();
        self.text.push_str(&other.text);
        self.bold.extend(
            other
                .bold
                .into_iter()
                .map(|range| range.start + shift..range.end + shift),
        );
    }

    pub fn fill(template: &str, args: &[Self]) -> Self {
        let mut out = Self::default();
        let mut rest = template;
        while let Some(open) = rest.find('{') {
            let Some(len) = rest[open..].find('}') else {
                break;
            };
            out.text.push_str(&rest[..open]);
            let arg = rest[open + 1..open + len]
                .parse::<usize>()
                .ok()
                .and_then(|at| args.get(at));
            match arg {
                Some(arg) => out.append(arg.clone()),
                None => out.text.push_str(&rest[open..open + len + 1]),
            }
            rest = &rest[open + len + 1..];
        }
        out.text.push_str(rest);
        out
    }
}

pub fn reaction_text(emoji: &str, names: &[String], count: usize) -> ReactionWords {
    let others = count.saturating_sub(names.len());
    let more = ReactionWords::plain(&i18n::trn("{n} other", "{n} others", others));
    let people = match (names, others) {
        ([one], 0) => ReactionWords::name(one),
        ([one], _) => ReactionWords::fill(tr("common.0_and_1"), &[ReactionWords::name(one), more]),
        ([one, two], 0) => ReactionWords::fill(
            tr("common.0_and_1"),
            &[ReactionWords::name(one), ReactionWords::name(two)],
        ),
        ([one, two], _) => ReactionWords::fill(
            tr("common.0_1_and_2"),
            &[ReactionWords::name(one), ReactionWords::name(two), more],
        ),
        ([one, two, three], 0) => ReactionWords::fill(
            tr("common.0_1_and_2"),
            &[
                ReactionWords::name(one),
                ReactionWords::name(two),
                ReactionWords::name(three),
            ],
        ),
        ([one, two, three, ..], _) => ReactionWords::fill(
            tr("message.reaction_chips.0_1_2_and_3"),
            &[
                ReactionWords::name(one),
                ReactionWords::name(two),
                ReactionWords::name(three),
                more,
            ],
        ),
        _ => ReactionWords::plain(&i18n::fill(tr("message.reaction_chips.people"), &[&count])),
    };
    let verb = if count > 1 {
        tr("message.reaction_chips.0_have_reacted_with_1")
    } else {
        tr("message.reaction_chips.0_reacted_with_1")
    };
    ReactionWords::fill(verb, &[people, ReactionWords::plain(emoji)])
}
