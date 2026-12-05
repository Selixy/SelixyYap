use selixyyap_core::{
    application::{ModalField, SelectMenu},
    i18n::tr,
};

pub fn required_label(label: &str, required: bool) -> String {
    if required {
        format!("{label} *")
    } else {
        label.to_owned()
    }
}

pub fn select_summary(field: &ModalField) -> (String, bool) {
    let summary: Vec<&str> = field
        .values
        .iter()
        .map(|value| {
            field
                .options
                .iter()
                .find(|option| &option.value == value)
                .map_or(value.as_str(), |option| option.label.as_str())
        })
        .collect();
    let summary = summary.join(", ");
    if !summary.is_empty() {
        (summary, true)
    } else if !field.placeholder.is_empty() {
        (field.placeholder.clone(), false)
    } else {
        (tr("bot_modal.make_a_selection").to_owned(), false)
    }
}

pub fn select_matches(select: &SelectMenu) -> Vec<usize> {
    let query = select.query.to_lowercase();
    select
        .choices
        .iter()
        .enumerate()
        .filter(|(_, choice)| {
            query.is_empty()
                || choice.label.to_lowercase().contains(&query)
                || choice.description.to_lowercase().contains(&query)
        })
        .map(|(index, _)| index)
        .collect()
}

pub fn select_searchable(kind: u64) -> bool {
    matches!(kind, 5..=8)
}

pub fn select_field(kind: u64) -> bool {
    matches!(kind, 3 | 5..=8)
}
