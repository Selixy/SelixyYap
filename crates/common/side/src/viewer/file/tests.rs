use super::suggested_name;

#[test]
fn a_saved_files_name_keeps_only_its_own_safe_name() {
    assert_eq!(suggested_name("../../etc/passwd"), "passwd");
    assert_eq!(suggested_name(".hidden"), "hidden");
    assert_eq!(suggested_name("cat\u{202e}gnp.exe"), "catgnp.exe");
    assert_eq!(suggested_name(""), "attachment");
}

#[test]
fn the_details_round_the_weight_up_to_a_megabyte() {
    let line = super::details_size((1836, 3264), 325_632);
    assert_eq!(line, "1836x3264 (1 MB)");
}
