use super::suggested_name;

#[test]
fn a_saved_files_name_keeps_only_its_own_safe_name() {
    assert_eq!(suggested_name("../../etc/passwd"), "passwd");
    assert_eq!(suggested_name(".hidden"), "hidden");
    assert_eq!(suggested_name("cat\u{202e}gnp.exe"), "catgnp.exe");
    assert_eq!(suggested_name(""), "attachment");
}
