use super::kept_source;

#[test]
fn keeps_the_received_content_only_where_the_shown_text_lost_it() {
    let content = "<@!2> <:a:1> <:a:3> :a: <t:0:R>";
    assert_eq!(
        kept_source(content, "@Alex :a: :a: :a: hier").as_deref(),
        Some(content),
    );
    assert_eq!(kept_source("salut", "salut"), None);
}
