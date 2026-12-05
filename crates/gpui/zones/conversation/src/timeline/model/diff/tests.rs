use super::splices;

fn same(old: &(u8, u8), new: &(u8, u8)) -> bool {
    old.0 == new.0
}

#[test]
fn nothing_changes() {
    let rows = [(1, 0), (2, 0)];
    assert!(splices(&rows, &rows, same).is_empty());
}

#[test]
fn earlier_history_is_inserted_above() {
    let old = [(3, 1), (4, 0)];
    let new = [(1, 1), (2, 0), (3, 0), (4, 0)];
    assert_eq!(splices(&old, &new, same), vec![(0..1, 1), (0..0, 2)]);
}

#[test]
fn a_new_message_and_an_edit() {
    let old = [(1, 0), (2, 0)];
    let new = [(1, 5), (2, 0), (3, 0)];
    assert_eq!(splices(&old, &new, same), vec![(2..2, 1), (0..1, 1)]);
}

#[test]
fn a_removed_message() {
    let old = [(1, 0), (2, 0), (3, 0)];
    let new = [(1, 0), (3, 0)];
    assert_eq!(splices(&old, &new, same), vec![(1..2, 0)]);
}
