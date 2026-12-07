use selixyyap_discord::api::DiscordError;
use tokio::sync::mpsc::UnboundedSender;

use super::{Discord, Done, open_channel::OpenChannel};

fn refusal_reason(error: &anyhow::Error) -> Option<String> {
    let refusal = error.downcast_ref::<DiscordError>()?;
    let field = refusal.field_message.clone();
    Some(field.unwrap_or_else(|| refusal.message.clone()))
}

impl OpenChannel {
    pub fn vote(
        &mut self,
        discord: &Discord,
        done: &UnboundedSender<Done>,
        item: &str,
        answers: Vec<u64>,
    ) {
        let Some((id, before)) = self.poll_message(item).map(|message| {
            let answers = message.poll.iter().flat_map(|poll| &poll.answers);
            let mine = answers.filter(|answer| answer.me).map(|answer| answer.id);
            (message.id.clone(), mine.collect::<Vec<_>>())
        }) else {
            return;
        };
        self.vote_shown(&id, &answers);
        let (discord, done) = (discord.clone(), done.clone());
        let (room, channel) = (self.room.clone(), self.channel.clone());
        tokio::spawn(async move {
            if let Err(error) = discord.vote(&channel, &id, &answers).await {
                let _ = done.send(Done::VoteRefused {
                    room,
                    id,
                    before,
                    reason: refusal_reason(&error),
                });
            }
        });
    }

    pub(super) fn vote_shown(&mut self, id: &str, mine: &[u64]) {
        let order = id.parse().unwrap_or_default();
        let latest = self.latest.as_mut().map(|run| &mut run.messages);
        for messages in std::iter::once(&mut self.shown.messages).chain(latest) {
            let Some(message) = messages.get_mut(&order) else {
                continue;
            };
            let poll = message.poll.iter().flat_map(|poll| &poll.answers);
            let known: Vec<u64> = poll.map(|answer| answer.id).collect();
            for answer in known {
                message.vote(answer, true, mine.contains(&answer));
            }
            self.dirty = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use selixyyap_discord::api::DiscordError;

    use super::refusal_reason;

    #[test]
    fn a_refusal_says_what_the_web_client_says() {
        let refusal = |field_message: Option<&str>| {
            anyhow::Error::new(DiscordError {
                code: 50035,
                message: "Invalid Form Body".into(),
                field_message: field_message.map(str::to_owned),
            })
        };
        let said = |field| refusal_reason(&refusal(field));
        assert_eq!(said(Some("Too many.")).as_deref(), Some("Too many."));
        assert_eq!(said(None).as_deref(), Some("Invalid Form Body"));
        assert_eq!(refusal_reason(&anyhow::anyhow!("connection reset")), None);
    }
}
