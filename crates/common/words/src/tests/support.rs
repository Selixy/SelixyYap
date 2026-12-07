use std::{fs, path::Path};

use selixyyap_plugins::{Kept, Offers};

pub(super) fn offers(id: &str, binary: &Path, capabilities: &str) -> Offers {
    let description =
        format!(r#"{{"contract":1,"id":"{id}","name":"Fake","capabilities":{capabilities}}}"#);
    let name = binary.file_name().expect("a name").to_string_lossy();
    let described = binary.with_file_name(format!("{name}.plugin.json"));
    fs::write(described, description).expect("its description");
    let kept = Kept {
        binary: Some(binary.to_owned()),
        active: true,
    };
    Offers::read(&[(id.to_owned(), kept)].into())
}

#[cfg(unix)]
pub(super) fn script(folder: &Path, body: &str) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt;

    let program = folder.join("fake");
    fs::write(&program, format!("#!/bin/sh\n{body}")).expect("the program");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("executable");
    program
}
