// What folds on this device only: a category of the channel list, the folders of the rail.
use std::rc::Rc;

use gpui::App;
use selixyyap_core::application::MenuChoice;
use selixyyap_gpui_kit::MenuItem;

pub(crate) type Fold = Rc<dyn Fn(&mut App)>;

#[derive(Clone)]
pub(crate) struct Folding {
    pub(crate) folded: bool,
    pub(crate) all_folded: bool,
    pub(crate) toggle: Option<Fold>,
    pub(crate) fold_all: Fold,
}

impl Folding {
    pub(crate) fn offers(folding: Option<&Self>, choice: MenuChoice) -> bool {
        let Some(folding) = folding else {
            return false;
        };
        match choice {
            MenuChoice::CollapseCategory => folding.toggle.is_some(),
            MenuChoice::CollapseAllCategories => folding.toggle.is_some() && !folding.all_folded,
            MenuChoice::CloseAllFolders => folding.toggle.is_none() && !folding.all_folded,
            _ => false,
        }
    }

    pub(crate) fn wire(folding: Option<&Self>, item: MenuItem, choice: MenuChoice) -> MenuItem {
        let Some(folding) = folding else {
            return item;
        };
        let (item, fold) = match (choice, &folding.toggle) {
            (MenuChoice::CollapseCategory, Some(toggle)) => {
                (item.checked(folding.folded), toggle.clone())
            }
            (MenuChoice::CollapseAllCategories | MenuChoice::CloseAllFolders, _) => {
                (item, folding.fold_all.clone())
            }
            _ => return item,
        };
        item.on_click(move |_, _, cx| fold(cx))
    }
}
