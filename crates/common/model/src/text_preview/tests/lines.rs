use crate::text_preview::*;

fn numbered(count: usize, left: u64) -> TextPreview {
    let content = (1..=count)
        .map(|line| line.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    TextPreview { content, left }
}

#[test]
fn collapsed_shows_six_lines_and_expanded_a_hundred() {
    let preview = numbered(206, 0);
    let folded = preview.excerpt(false);
    assert_eq!(folded.text, "1\n2\n3\n4\n5\n6");
    assert_eq!((folded.lines, folded.hidden_lines), (206, None));
    let open = preview.excerpt(true);
    assert!(open.text.ends_with("\n100"));
    assert_eq!(open.hidden_lines, Some(106));
}

#[test]
fn a_short_file_does_not_fold_and_a_cut_one_tells_what_is_left() {
    assert!(!numbered(6, 0).excerpt(false).foldable);
    assert!(numbered(7, 0).excerpt(false).foldable);
    assert_eq!(numbered(3, 12).excerpt(false).bytes_left, Some(12));
}
