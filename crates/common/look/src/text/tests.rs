use super::{count_badge, initials, server_initials, voice_time};

#[test]
fn a_count_past_ninety_nine_reads_as_more() {
    assert_eq!(count_badge(0), "");
    assert_eq!(count_badge(99), "99");
    assert_eq!(count_badge(100), "99+");
}

#[test]
fn a_voice_time_rounds_up_to_the_second() {
    assert_eq!(voice_time(1), "0:01");
    assert_eq!(voice_time(3_723_000), "1:02:03");
}

#[test]
fn a_server_takes_three_letters_and_a_person_one() {
    assert_eq!(server_initials("co-op crew of the night"), "CCO");
    assert_eq!(initials("sam"), "S");
    assert_eq!(server_initials("  "), "?");
}
