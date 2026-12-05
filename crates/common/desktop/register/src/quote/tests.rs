use super::{windows_argument, windows_program};

#[test]
fn quotes_windows_arguments_as_windows_splits_them() {
    assert_eq!(windows_argument("--background"), "--background");
    assert_eq!(
        windows_argument(r"C:\Users\A B\SelixyYap\selixyyap.exe"),
        r#""C:\Users\A B\SelixyYap\selixyyap.exe""#
    );
    assert_eq!(windows_argument(r"C:\A B\"), r#""C:\A B\\""#);
    assert_eq!(windows_argument(r#"say "hi""#), r#""say \"hi\"""#);
    assert_eq!(windows_argument(""), r#""""#);
}

#[test]
fn quotes_a_program_whether_or_not_it_needs_it() {
    assert_eq!(
        windows_program(r"C:\Apps\SelixyYap\selixyyap.exe"),
        r#""C:\Apps\SelixyYap\selixyyap.exe""#
    );
    assert_eq!(
        windows_program(r"C:\A B\selixyyap.exe"),
        r#""C:\A B\selixyyap.exe""#
    );
}
