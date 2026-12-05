#[cfg(target_os = "linux")]
use crate::paste::files;
use crate::paste::parse::percent_decode;

#[cfg(target_os = "linux")]
#[test]
fn reads_local_files_from_a_uri_list() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("a map #1.txt");
    std::fs::write(&file, "map").unwrap();
    let encoded = file
        .to_str()
        .unwrap()
        .replace(' ', "%20")
        .replace('#', "%23");
    let list = format!(
        "# copied\r\nfile://{encoded}\r\nfile://localhost{encoded}\r\nhttps://example.com/a.png\r\nfile:///no/such/file\r\n"
    );
    assert_eq!(files(&list), vec![file.clone(), file]);
}

#[test]
fn reads_no_percent_escape_it_cannot_decode() {
    assert_eq!(percent_decode("%zz"), None);
    assert_eq!(percent_decode("%20"), Some(" ".into()));
}
