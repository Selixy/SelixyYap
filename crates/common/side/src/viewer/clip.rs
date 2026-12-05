use selixyyap_core::chat::Video;
use selixyyap_look::clock_text;

pub fn video_time(at_ms: u64, duration_ms: Option<u64>) -> String {
    let clock = |ms: u64| clock_text(ms / 1000);
    match duration_ms {
        Some(duration) => format!("{} / {}", clock(at_ms.min(duration)), clock(duration)),
        None => clock(at_ms),
    }
}

pub fn video_progress(video: &Video, shown_ms: u64) -> (u64, f32) {
    let at = match video.duration_ms {
        Some(duration) if video.ended => duration,
        _ => shown_ms,
    };
    let progress = match video.duration_ms {
        Some(duration) if duration > 0 => (at as f32 / duration as f32).min(1.0),
        _ => 0.0,
    };
    (at, progress)
}
