use std::{process::Stdio, sync::Arc};

use selixyyap_model::chat::AnimationReader;

use crate::sandbox::{
    animation, confine, frames, serve::serve, sound,
    worker::{Link, isolate_with},
};

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../testing/fixtures")
            .join(name),
    )
    .unwrap()
}

fn confined_thread() -> std::io::Result<Link> {
    let (asked, from_client) = std::io::pipe()?;
    let (answered, to_client) = std::io::pipe()?;
    std::thread::spawn(move || {
        confine();
        serve(asked, to_client)
    });
    Ok(Link {
        child: None,
        to: Box::new(from_client),
        from: Box::new(answered),
    })
}

fn crashing_process() -> std::io::Result<Link> {
    let mut child = std::process::Command::new("sh")
        .args(["-c", "exit 1"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let to = child.stdin.take().unwrap();
    let from = child.stdout.take().unwrap();
    Ok(Link {
        child: Some(child),
        to: Box::new(to),
        from: Box::new(from),
    })
}

#[cfg(target_os = "linux")]
#[test]
fn a_confined_worker_opens_no_file_socket_or_process() {
    std::thread::spawn(|| {
        confine();
        assert!(std::fs::File::open("/etc/hostname").is_err());
        assert!(std::fs::read_dir("/").is_err());
        assert!(std::net::UdpSocket::bind("127.0.0.1:0").is_err());
        assert!(std::net::TcpStream::connect("127.0.0.1:9").is_err());
        assert!(std::os::unix::net::UnixStream::connect("/run/dbus/system_bus_socket").is_err());
        assert!(std::process::Command::new("true").status().is_err());
    })
    .join()
    .unwrap();
    assert!(std::fs::File::open(env!("CARGO_MANIFEST_DIR")).is_ok());
}

#[test]
fn decodes_in_a_confined_worker_and_outlives_its_crash() {
    let video = fixture("gif-vp9.webm");
    let tone = fixture("voice-tone.ogg");
    isolate_with(confined_thread);
    let shown = animation(&video, 32, 32).unwrap();
    assert_eq!((shown.width, shown.height), (32, 18));
    assert_eq!(shown.delays, [100; 10]);
    let reader = AnimationReader::Memory(std::io::Cursor::new(Arc::from(&video[..])));
    let played: Vec<_> = frames(reader, 32, 18).collect();
    assert_eq!(played.len(), 10);
    assert_eq!(played[0], shown.rgba);
    assert!(sound(&tone, 6).unwrap().len() > 48_000);
    assert!(animation(b"\0\0\0\x20ftypisom not really", 32, 32).is_none());
    isolate_with(crashing_process);
    assert!(animation(&video, 32, 32).is_none());
    assert!(sound(&tone, 6).is_err());
    isolate_with(confined_thread);
    assert_eq!(animation(&video, 32, 32).unwrap().delays, [100; 10]);
}
