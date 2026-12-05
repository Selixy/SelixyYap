use crate::*;

pub fn runs(markdown: &str) -> Vec<Run> {
    parse(markdown, &[], 0x00a8fc, "m", |_| false)
        .parts
        .remove(0)
        .runs
}
