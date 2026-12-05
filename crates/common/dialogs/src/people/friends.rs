pub fn matches_name(name: &str, filter: &str) -> bool {
    let query = filter.trim().to_lowercase();
    query.is_empty() || name.to_lowercase().contains(&query)
}
