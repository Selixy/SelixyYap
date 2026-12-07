use selixyyap_core::{
    i18n::{self, tr},
    text_preview::Excerpt,
};

const UNIT: u64 = 1000;

pub(super) fn size_label(bytes: u64) -> String {
    let kilobytes = bytes.div_ceil(UNIT);
    if bytes < UNIT * UNIT {
        return tr("text_preview.kilobytes").replace("{size}", &kilobytes.to_string());
    }
    let megabytes = bytes.div_ceil(UNIT * UNIT);
    if megabytes < UNIT {
        return tr("text_preview.megabytes").replace("{size}", &megabytes.to_string());
    }
    let tenths = (megabytes + 50) / 100;
    let gigabytes = format!("{}.{}", tenths / 10, tenths % 10);
    tr("text_preview.gigabytes").replace("{size}", gigabytes.trim_end_matches(".0"))
}

pub(super) fn fold_label(expanded: bool, excerpt: &Excerpt<'_>) -> String {
    let lines = i18n::trn("{n} line", "{n} lines", excerpt.lines);
    let lines = match excerpt.bytes_left {
        Some(_) => tr("text_preview.more_than").replace("{lines}", &lines),
        None => lines,
    };
    let verb = if expanded {
        tr("text_preview.collapse")
    } else {
        tr("text_preview.expand")
    };
    format!("{verb} ({lines})")
}

pub(super) fn notice(excerpt: &Excerpt<'_>) -> Option<(&'static str, String)> {
    if let Some(left) = excerpt.bytes_left {
        let words = tr("text_preview.bytes_left").replace("{size}", &size_label(left));
        return Some(("...", words));
    }
    let hidden = excerpt.hidden_lines?;
    let words = i18n::trn("({n} line left)", "({n} lines left)", hidden);
    Some(("\n...", words))
}
