use super::Masonry;

#[test]
fn masonry_fills_the_shortest_column_first() {
    let mut masonry = Masonry::new(474.0);
    assert_eq!(masonry.columns.len(), 2);
    assert_eq!(masonry.width, 231.0);
    assert_eq!(masonry.place(100.0), (12.0, 12.0));
    assert_eq!(masonry.place(300.0), (255.0, 12.0));
    assert_eq!(masonry.place(50.0), (12.0, 124.0));
    assert_eq!(masonry.place(50.0), (12.0, 186.0));
    assert_eq!(masonry.bottom(), 324.0);
    assert_eq!(Masonry::new(2400.0).columns.len(), 8);
}
