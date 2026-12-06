use selixyyap_core::{clock, i18n::tr};

pub(super) fn since(count: String, sent: u64, twelve_hour: bool) -> String {
    let time = clock::time_on(sent, twelve_hour);
    let today = clock::day(sent) == clock::day(clock::now_ms() / 1000);
    if today {
        tr("timeline.view.0_since_1")
            .replace("{0}", &count)
            .replace("{1}", &time)
    } else {
        tr("timeline.view.0_since_1_on_2")
            .replace("{0}", &count)
            .replace("{1}", &time)
            .replace("{2}", &clock::day(sent))
    }
}
