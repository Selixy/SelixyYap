use crate::text_preview::*;

#[test]
fn names_follow_the_last_extension_as_the_web_client_does() {
    assert!(previewable("Instalatiuon.md"));
    assert!(previewable("main.rs"));
    assert!(previewable("notes.old.txt"));
    assert!(!previewable("setup.exe"));
    assert!(!previewable("README.MD"));
    assert!(markdown_name("a.mkd"));
    assert!(!markdown_name("a.txt"));
}

#[test]
fn markdown_splits_on_blank_lines_outside_code() {
    let source = "# a\n\ntext\nmore\n\n\n```\nx\n\ny\n```\n";
    let blocks = markdown_blocks(source);
    assert_eq!(blocks, ["# a", "text\nmore", "```\nx\n\ny\n```"]);
}

#[test]
fn headings_and_lists_end_a_paragraph_without_a_blank_line() {
    let source = "# a\ntext :\n- one\n  more\n- two\n## b";
    let blocks = markdown_blocks(source);
    assert_eq!(blocks, ["# a", "text :", "- one\n  more\n- two", "## b"]);
}

#[test]
fn a_loading_preview_still_opens_in_the_text_window() {
    assert!(TextState::Loading.previews());
    assert!(!TextState::None.previews());
}
