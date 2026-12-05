use super::links::{clear_link_queue, drain_link_queue, queue_link};

#[test]
fn queued_links_are_taken_in_order_and_cleared() {
    let root = tempfile::tempdir().unwrap();
    queue_link(root.path(), "https://discord.com/channels/10/11").unwrap();
    queue_link(root.path(), "https://discord.com/users/99").unwrap();
    assert_eq!(
        drain_link_queue(root.path()),
        [
            "https://discord.com/channels/10/11",
            "https://discord.com/users/99"
        ]
    );
    assert!(drain_link_queue(root.path()).is_empty());
    queue_link(root.path(), "https://discord.gg/stale").unwrap();
    clear_link_queue(root.path());
    assert!(drain_link_queue(root.path()).is_empty());
}
