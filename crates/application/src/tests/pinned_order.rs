use super::*;

fn pinned_dms() -> Application {
    let mut app = Application::default();
    app.dispatch(Action::Navigate(Navigation::DirectMessages));
    app.state.pinned = ["a", "b", "c"].map(String::from).to_vec();
    app
}

fn shown() -> Vec<String> {
    ["a", "b", "c"].map(String::from).to_vec()
}

#[test]
fn a_pinned_dm_dragged_takes_the_place_of_the_one_it_is_dropped_on() {
    let mut app = pinned_dms();
    let move_to = |app: &mut Application, room: &str, onto: &str| {
        app.dispatch(Action::MovePinned {
            room: room.into(),
            onto: onto.into(),
        });
    };
    move_to(&mut app, "a", "c");
    assert_eq!(app.state.pinned, ["b", "c", "a"], "dragged down: after it");
    move_to(&mut app, "a", "b");
    assert_eq!(app.state.pinned, ["a", "b", "c"], "dragged up: before it");
    move_to(&mut app, "a", "a");
    move_to(&mut app, "a", "unpinned");
    move_to(&mut app, "unpinned", "a");
    assert_eq!(app.state.pinned, ["a", "b", "c"]);
}

#[test]
fn only_pinned_dms_drag_and_only_among_themselves() {
    let mut app = pinned_dms();
    assert!(app.draggable("b"));
    assert!(!app.draggable("unpinned"));
    let mut rows = shown();
    rows.push("unpinned".into());
    assert_eq!(app.droppable(&rows, 0), [true, true, true, false]);
    assert!(app.droppable(&rows, 3).iter().all(|can| !can));
    app.state.navigation = Navigation::Server("x".into());
    assert!(!app.draggable("b"), "not on the DM home");
}
