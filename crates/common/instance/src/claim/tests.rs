use std::{sync::mpsc::Receiver, time::Duration};

use super::{Instance, Launch, Refused, Start, claim_only, claim_with};

fn launch(token: Option<&str>, link: Option<&str>) -> Launch {
    Launch {
        token: token.map(str::to_owned),
        link: link.map(str::to_owned),
    }
}

fn opened(instance: &mut Instance) -> Receiver<Launch> {
    let (sender, receiver) = std::sync::mpsc::channel();
    instance.listen(move |launch| {
        let _ = sender.send(launch);
    });
    receiver
}

#[test]
fn a_later_start_shows_the_first_window() {
    let root = tempfile::tempdir().unwrap();
    let Start::Run(mut first) = claim_with(root.path(), true, false, Launch::default()) else {
        panic!("the first start runs");
    };
    let requests = opened(&mut first);
    let linked = launch(Some("token-1"), Some("https://discord.com/channels/10/11"));
    assert!(matches!(
        claim_with(root.path(), true, false, linked.clone()),
        Start::Handed
    ));
    let wait = Duration::from_secs(5);
    assert_eq!(requests.recv_timeout(wait).unwrap(), linked);
    assert!(matches!(
        claim_with(root.path(), true, false, Launch::default()),
        Start::Handed
    ));
    assert_eq!(requests.recv_timeout(wait).unwrap(), Launch::default());
    assert!(matches!(
        claim_with(root.path(), true, true, Launch::default()),
        Start::Handed
    ));
    let Start::Run(another) = claim_with(root.path(), false, false, Launch::default()) else {
        panic!("allowed, a later start runs");
    };
    assert!(another._lock.is_none() && another.listener.is_none());
    assert!(requests.recv_timeout(Duration::from_millis(200)).is_err());
    drop(first);
    assert!(matches!(
        claim_with(root.path(), true, false, Launch::default()),
        Start::Run(Instance {
            _lock: Some(_),
            listener: Some(_)
        })
    ));
}

#[test]
fn a_held_folder_is_refused_without_asking_for_its_window() {
    let root = tempfile::tempdir().unwrap();
    let mut first = claim_only(root.path()).ok().expect("the first start runs");
    let requests = opened(&mut first);
    assert!(matches!(claim_only(root.path()), Err(Refused::Running)));
    assert!(requests.recv_timeout(Duration::from_millis(200)).is_err());
    drop(first);
    assert!(claim_only(root.path()).is_ok());
}
