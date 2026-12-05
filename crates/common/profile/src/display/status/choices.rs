use selixyyap_core::application::ClearAfter;

pub fn clear_after(index: usize) -> ClearAfter {
    match index {
        1 => ClearAfter::Minutes(30),
        2 => ClearAfter::Minutes(60),
        3 => ClearAfter::Minutes(240),
        4 => ClearAfter::Today,
        _ => ClearAfter::Never,
    }
}
