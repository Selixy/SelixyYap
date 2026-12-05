use crate::chat::ChatMessage;

const GROUP_SECONDS: u64 = 7 * 60;

impl ChatMessage {
    pub fn continues(&self, before: &ChatMessage) -> bool {
        if before.notice.is_some() || self.notice.is_some() {
            return false;
        }
        let close = before.timestamp == 0
            || self.timestamp == 0
            || self.timestamp.abs_diff(before.timestamp) <= GROUP_SECONDS;
        self.reply.is_none() && self.used.is_none() && before.writer() == self.writer() && close
    }

    fn writer(&self) -> &str {
        if self.sender.is_empty() {
            &self.author
        } else {
            &self.sender
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::chat::ChatMessage;

    fn message(sender: &str, timestamp: u64) -> ChatMessage {
        ChatMessage {
            sender: sender.into(),
            author: sender.into(),
            timestamp,
            ..ChatMessage::default()
        }
    }

    #[test]
    fn a_group_holds_one_persons_messages_for_seven_minutes() {
        let first = message("ann", 1_000_000);
        assert!(message("ann", 1_000_000 + 6 * 60).continues(&first));
        assert!(!message("ann", 1_000_000 + 8 * 60).continues(&first));
        assert!(!message("bob", 1_000_010).continues(&first));
    }
}
