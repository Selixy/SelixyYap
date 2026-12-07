use selixyyap_core::chat::Wishlist;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pane {
    Board,
    #[default]
    Activity,
    Wishlist,
    Friends,
    Servers,
}

pub fn offered(own: bool, boarded: bool, wishlist: &Wishlist) -> Vec<Pane> {
    let listed = own || matches!(wishlist, Wishlist::Loaded(items) if !items.is_empty());
    let mut panes = Vec::new();
    if boarded {
        panes.push(Pane::Board);
    }
    panes.push(Pane::Activity);
    if listed {
        panes.push(Pane::Wishlist);
    }
    if !own {
        panes.extend([Pane::Friends, Pane::Servers]);
    }
    panes
}

#[cfg(test)]
mod tests {
    use selixyyap_core::chat::{Wishlist, WishlistItem};

    use super::{Pane, offered};

    #[test]
    fn someone_elses_wishlist_tab_needs_something_on_the_list() {
        let without = [Pane::Activity, Pane::Friends, Pane::Servers];
        assert_eq!(offered(false, false, &Wishlist::Loading), without);
        assert_eq!(offered(false, false, &Wishlist::Hidden), without);
        assert_eq!(offered(false, false, &Wishlist::Loaded(Vec::new())), without);
        let items = vec![WishlistItem::default()];
        assert!(offered(false, false, &Wishlist::Loaded(items)).contains(&Pane::Wishlist));
        assert_eq!(
            offered(true, false, &Wishlist::Unasked),
            [Pane::Activity, Pane::Wishlist]
        );
    }

    #[test]
    fn a_board_comes_first_when_there_is_one() {
        let panes = offered(false, true, &Wishlist::Unasked);
        assert_eq!(panes[0], Pane::Board);
    }
}
