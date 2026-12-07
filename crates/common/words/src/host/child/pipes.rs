use std::{
    io::{BufRead, BufReader},
    path::Path,
    process::{Child, ChildStdin, ChildStdout},
    sync::mpsc::{self, Receiver},
};

use selixyyap_plugins::command;

fn lines(output: ChildStdout) -> Receiver<String> {
    let (send, received) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(output).lines().map_while(Result::ok) {
            if send.send(line).is_err() {
                break;
            }
        }
    });
    received
}

pub(super) fn spawn(
    binary: &Path,
    data: &Path,
) -> std::io::Result<(Child, ChildStdin, Receiver<String>)> {
    std::fs::create_dir_all(data)?;
    let mut child = command(binary, data).spawn()?;
    let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
        return Err(std::io::Error::other("no pipes"));
    };
    Ok((child, input, lines(output)))
}
