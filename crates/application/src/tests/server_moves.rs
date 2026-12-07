use super::server_order::{id, moved, rail};
use super::*;
use selixyyap_discord::service::Status;

const GAMES: &str = "discord-folder:7";

#[test]
fn a_server_outside_folders_moves_to_an_end_of_the_rail_or_into_a_folder() {
    let mut app = rail(Status::Online);
    let moves = app.server_moves(&id("10")).unwrap();
    assert_eq!(moves.out, None, "in no folder");
    assert!(!moves.inside);
    assert_eq!(moves.ends, Some((None, Some(ServerDrop::After(GAMES.into())))));
    assert_eq!(
        moves.folders,
        vec![(GAMES.to_owned(), Some(ServerDrop::Into(GAMES.into())))]
    );
    assert!(moved(&mut app, &id("10"), ServerDrop::After(GAMES.into())).is_some());
}

#[test]
fn a_server_in_a_folder_moves_within_it_or_out_after_it() {
    let app = rail(Status::Online);
    let moves = app.server_moves(&id("30")).unwrap();
    assert!(moves.inside);
    assert_eq!(moves.out, Some(ServerDrop::After(GAMES.into())));
    assert_eq!(moves.ends, Some((None, Some(ServerDrop::After(id("40"))))));
    assert_eq!(moves.folders, vec![(GAMES.to_owned(), None)]);
}

#[test]
fn a_folder_only_moves_along_the_rail() {
    let app = rail(Status::Online);
    let moves = app.server_moves(GAMES).unwrap();
    assert!(moves.folders.is_empty());
    assert_eq!(moves.ends, Some((Some(ServerDrop::Before(id("10"))), None)));
}
