use selixyyap_core::{
    application::{ThreadList, ThreadSections},
    chat::ListedThread,
    i18n::{self, tr},
};

pub fn thread_headings(sections: &ThreadSections) -> [(&[ListedThread], String); 3] {
    let joined = i18n::trn(
        "{n} joined thread",
        "{n} joined threads",
        sections.joined.len(),
    );
    let other = i18n::trn(
        "{n} other active thread",
        "{n} other active threads",
        sections.other.len(),
    );
    [
        (sections.joined.as_slice(), joined.to_uppercase()),
        (sections.other.as_slice(), other.to_uppercase()),
        (
            sections.older.as_slice(),
            tr("header_popovers.older_threads").into(),
        ),
    ]
}

pub fn thread_note(list: &ThreadList, empty: bool) -> Option<String> {
    match list.search.as_ref().map(|search| &search.found) {
        Some(None) => Some(tr("common.searching").to_owned()),
        Some(Some(Err(error))) => Some(error.clone()),
        Some(Some(Ok(_))) => None,
        None if empty && list.loading => Some(tr("header_popovers.loading_threads").into()),
        None if empty => list.error.clone(),
        None => None,
    }
}
