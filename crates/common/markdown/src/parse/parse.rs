use crate::*;

pub fn parse(
    markdown: &str,
    mentions: &[Mentioned],
    link_color: u32,
    item: &str,
    revealed: impl Fn(usize) -> bool,
) -> Body {
    let split = blocks::split(markdown).unwrap_or_else(|| {
        vec![Block {
            kind: Kind::Text,
            quoted: false,
            runs: std::iter::once(0..markdown.len()).collect(),
        }]
    });
    let mut spoilers = 0;
    let mut parts = Vec::with_capacity(split.len());
    for (index, block) in split.iter().enumerate() {
        let typed = block.text(markdown);
        let runs = if block.kind == Kind::Code {
            vec![Run {
                text: typed.into_owned(),
                code: true,
                ..Run::default()
            }]
        } else {
            let here: Vec<Mentioned> = mentions
                .iter()
                .filter_map(|mention| {
                    let at: Vec<usize> = mention
                        .at
                        .iter()
                        .filter_map(|&at| block.offset(at, mention.text.len()))
                        .collect();
                    (!at.is_empty()).then(|| Mentioned {
                        at,
                        ..mention.clone()
                    })
                })
                .collect();
            let linked = mention::linked(&typed, &here, link_color);
            let marked = spoiler::mark(&linked, item, spoilers, &revealed);
            spoilers += spoiler::count(&linked);
            inline(&links::mark_masked(&links::linkify(&marked)))
        };
        let (margin, padding) = spacing(&split, index);
        parts.push(Part {
            shape: match block.kind {
                Kind::Text => Shape::Text,
                Kind::Heading(level) => Shape::Heading(level),
                Kind::Subtext => Shape::Subtext,
                Kind::Code => Shape::Code,
            },
            quoted: block.quoted,
            quote_start: block.quoted && !(index > 0 && split[index - 1].quoted),
            quote_end: block.quoted && !split.get(index + 1).is_some_and(|next| next.quoted),
            margin,
            padding,
            runs,
        });
    }
    let body = Body {
        jumbo: false,
        parts,
    };
    Body {
        jumbo: only_emoji(&body.plain()),
        ..body
    }
}
