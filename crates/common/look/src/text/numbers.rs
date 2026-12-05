// Le nombre qu'une pastille montre, et les durées des lecteurs et des appels :
// `0:42`, `12:05` ou `1:02:03`.

const MOST: u64 = 99;
const BEYOND: &str = "99+";

pub fn count_badge(count: u64) -> String {
    match count {
        0 => String::new(),
        count if count > MOST => BEYOND.into(),
        count => count.to_string(),
    }
}

pub fn clock_text(seconds: u64) -> String {
    match seconds / 3600 {
        0 => format!("{}:{:02}", seconds / 60, seconds % 60),
        hours => format!("{hours}:{:02}:{:02}", seconds / 60 % 60, seconds % 60),
    }
}

pub fn voice_time(ms: u64) -> String {
    clock_text(ms.div_ceil(1000))
}
