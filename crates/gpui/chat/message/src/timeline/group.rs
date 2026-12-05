use selixyyap_core::chat::ChatMessage;

pub fn grouped(previous: Option<&ChatMessage>, message: &ChatMessage) -> bool {
    previous.is_some_and(|previous| message.continues(previous))
}
