use std::{
    sync::{
        Mutex, OnceLock, PoisonError,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};

pub fn test_server() -> Option<&'static str> {
    static SERVER: OnceLock<Option<String>> = OnceLock::new();
    SERVER
        .get_or_init(|| {
            let server = std::env::var("SELIXYYAP_DISCORD_TEST_SERVER").ok()?;
            let server = server.trim().trim_end_matches('/');
            (!server.is_empty()).then(|| server.to_owned())
        })
        .as_deref()
}

pub const TEST_TOKEN: &str = "selixyyap-test-token";

fn firefox_version() -> i64 {
    const FIRST: i64 = 155;
    let first = chrono::NaiveDate::from_ymd_opt(2026, 9, 1).expect("a real date");
    let days = (chrono::Utc::now().date_naive() - first).num_days();
    FIRST + days.max(0) / 14 - 1
}

pub fn user_agent() -> &'static str {
    static AGENT: OnceLock<String> = OnceLock::new();
    AGENT.get_or_init(|| {
        let version = firefox_version();
        format!(
            "Mozilla/5.0 (X11; Linux x86_64; rv:{version}.0) Gecko/20100101 Firefox/{version}.0"
        )
    })
}

pub const LOCALE: &str = "en-US";

pub const ACCEPT_LANGUAGE: &str = "en-US,en;q=0.9";

pub fn timezone() -> Option<&'static str> {
    static ZONE: OnceLock<Option<String>> = OnceLock::new();
    ZONE.get_or_init(|| iana_time_zone::get_timezone().ok())
        .as_deref()
}

const CLIENT_BUILD_NUMBER: u64 = 637268;
static BUILD_NUMBER: AtomicU64 = AtomicU64::new(0);
static LEARNED: AtomicBool = AtomicBool::new(false);

pub fn build_number() -> u64 {
    match BUILD_NUMBER.load(Ordering::Relaxed) {
        0 => CLIENT_BUILD_NUMBER,
        number => number,
    }
}

pub(crate) fn knows_build_number() -> bool {
    LEARNED.load(Ordering::Relaxed)
}

pub(crate) fn has_build_number() -> bool {
    BUILD_NUMBER.load(Ordering::Relaxed) != 0
}

pub(crate) fn recall_build_number(number: u64) {
    let _ = BUILD_NUMBER.compare_exchange(0, number, Ordering::Relaxed, Ordering::Relaxed);
}

pub(crate) fn learn_build_number(page: &[u8]) -> bool {
    const KEY: &[u8] = br#""BUILD_NUMBER":""#;
    let Some(at) = page.windows(KEY.len()).position(|window| window == KEY) else {
        return false;
    };
    let digits = &page[at + KEY.len()..];
    let end = digits
        .iter()
        .position(|byte| !byte.is_ascii_digit())
        .unwrap_or(digits.len());
    let Some(number) = std::str::from_utf8(&digits[..end])
        .ok()
        .and_then(|digits| digits.parse::<u64>().ok())
        .filter(|&number| number > 0)
    else {
        return false;
    };
    BUILD_NUMBER.store(number, Ordering::Relaxed);
    LEARNED.store(true, Ordering::Relaxed);
    true
}

pub(crate) fn known_build_number() -> u64 {
    BUILD_NUMBER.load(Ordering::Relaxed)
}

fn uuid(cleared: u128) -> String {
    let mut bits = rand::random::<u128>();
    bits = (bits & !(0xf << 76)) | (0x4 << 76);
    bits = (bits & !(0x3 << 62)) | (0x2 << 62);
    bits &= !cleared;
    let hex = format!("{bits:032x}");
    format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    )
}

fn launch_id() -> &'static str {
    static ID: OnceLock<String> = OnceLock::new();
    ID.get_or_init(|| uuid(0))
}

fn launch_signature() -> &'static str {
    const MODIFICATIONS: u128 = 0x0080_1010_0810_0800_2081_0040_0100_0800;
    static SIGNATURE: OnceLock<String> = OnceLock::new();
    SIGNATURE.get_or_init(|| uuid(MODIFICATIONS))
}

fn heartbeat_session_id() -> String {
    const AGE: Duration = Duration::from_secs(30 * 60);
    static SESSION: Mutex<Option<(Instant, String)>> = Mutex::new(None);
    let mut session = SESSION.lock().unwrap_or_else(PoisonError::into_inner);
    if session
        .as_ref()
        .is_none_or(|(started, _)| started.elapsed() >= AGE)
    {
        *session = Some((Instant::now(), uuid(0)));
    }
    session
        .as_ref()
        .map(|(_, id)| id.clone())
        .unwrap_or_default()
}

pub fn properties() -> Value {
    json!({
        "os": "Linux",
        "browser": "Firefox",
        "device": "",
        "system_locale": "en-US",
        "has_client_mods": false,
        "browser_user_agent": user_agent(),
        "browser_version": format!("{}.0", firefox_version()),
        "os_version": "",
        "referrer": "",
        "referring_domain": "",
        "referrer_current": "",
        "referring_domain_current": "",
        "release_channel": "stable",
        "client_build_number": build_number(),
        "client_event_source": null,
        "client_launch_id": launch_id(),
        "launch_signature": launch_signature(),
        "client_heartbeat_session_id": heartbeat_session_id(),
    })
}

pub fn super_properties() -> String {
    STANDARD.encode(properties().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_build_number_from_the_web_page() {
        recall_build_number(600000);
        assert!(has_build_number() && !knows_build_number());
        assert_eq!(build_number(), 600000);
        assert!(!learn_build_number(
            b"<script>window.GLOBAL_ENV = {}</script>"
        ));
        assert!(!learn_build_number(br#"{"BUILD_NUMBER":""}"#));
        assert!(learn_build_number(
            br#"GLOBAL_ENV = {"NODE_ENV":"production","BUILD_NUMBER":"637268","PROJECT_ENV":"production"}"#
        ));
        assert_eq!(build_number(), 637268);
        assert!(knows_build_number());
        recall_build_number(600000);
        assert_eq!(build_number(), 637268, "the one read this run stays");
    }

    #[test]
    fn launch_signatures_report_no_modifications() {
        let signature = launch_signature().replace('-', "");
        let bits = u128::from_str_radix(&signature, 16).unwrap();
        assert_eq!(bits & 0x0080_1010_0810_0800_2081_0040_0100_0800, 0);
        assert_eq!(launch_id().len(), 36);
        assert_eq!(&launch_id()[14..15], "4");
    }

    #[test]
    fn claims_a_firefox_from_this_year() {
        assert!(firefox_version() >= 157);
        assert!(user_agent().contains(&format!("Firefox/{}.0", firefox_version())));
    }
}
