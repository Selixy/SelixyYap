use super::*;

const VOTER_PREFIX: &str = "poll\n";

pub fn voter_key(answer: u64) -> String {
    format!("{VOTER_PREFIX}{answer}")
}

pub(super) fn voter_answer(key: &str) -> Option<&str> {
    key.strip_prefix(VOTER_PREFIX)
}

impl AppState {
    pub(super) fn tip_count(&self, item: &str, key: &str) -> Option<usize> {
        let message = self.message(item)?;
        let Some(answer) = voter_answer(key) else {
            let reaction = message
                .reactions
                .iter()
                .find(|reaction| reaction.key == key);
            return reaction.map(|reaction| reaction.count);
        };
        let answers = &message.poll.as_ref()?.answers;
        let found = answers.iter().find(|found| found.id.to_string() == answer);
        found.map(|found| found.votes).filter(|votes| *votes > 0)
    }
}

pub(super) fn tip_request(room: String, item: String, key: String) -> Option<Command> {
    let (after, limit) = (None, TIP_PEOPLE);
    let Some(answer) = voter_answer(&key) else {
        return Some(Command::Reactors {
            room,
            item,
            key,
            after,
            limit,
        });
    };
    Some(Command::Voters {
        room,
        item,
        answer: answer.parse().ok()?,
        after,
        limit,
    })
}
