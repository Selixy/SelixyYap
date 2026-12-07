use serde::{Deserialize, Deserializer};

use crate::message::{Notice, PollOutcome};

#[derive(Deserialize)]
#[serde(untagged)]
enum Saved {
    Current(Notice),
    Former(FormerNotice),
}

#[derive(Deserialize)]
enum FormerNotice {
    PollResult,
}

pub(crate) fn saved_notice<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Notice>, D::Error> {
    let saved = Option::<Saved>::deserialize(deserializer)?;
    Ok(saved.map(|saved| match saved {
        Saved::Current(notice) => notice,
        Saved::Former(FormerNotice::PollResult) => Notice::PollResult(PollOutcome::default()),
    }))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::message::{Message, Notice, PollOutcome};

    #[test]
    fn a_poll_result_saved_without_its_outcome_still_reads() {
        let mut saved = serde_json::to_value(Message::default()).unwrap();
        saved["notice"] = json!("PollResult");
        let message: Message = serde_json::from_value(saved).unwrap();
        assert_eq!(
            message.notice,
            Some(Notice::PollResult(PollOutcome::default()))
        );
    }
}
