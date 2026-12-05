use super::{Block, mosaic};

fn sizes(count: usize) -> Vec<usize> {
    let items: Vec<usize> = (0..count).collect();
    mosaic(&items)
        .iter()
        .map(|block| match block {
            Block::Single(_) => 1,
            Block::Split { .. } => 3,
            Block::Row { items, .. } => items.len(),
        })
        .collect()
}

#[test]
fn pictures_are_arranged_in_rows() {
    assert!(sizes(0).is_empty());
    assert_eq!(sizes(1), [1]);
    assert_eq!(sizes(2), [2]);
    assert_eq!(sizes(3), [3]);
    assert_eq!(sizes(4), [2, 2]);
    assert_eq!(sizes(5), [2, 3]);
    assert_eq!(sizes(7), [1, 3, 3]);
    assert_eq!(sizes(9), [3, 3, 3]);
    assert_eq!(sizes(10), [1, 3, 3, 3]);
}
