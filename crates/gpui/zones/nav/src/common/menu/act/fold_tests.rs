use std::rc::Rc;

use selixyyap_core::application::MenuChoice::{
    CloseAllFolders, CollapseAllCategories, CollapseCategory, CopyId,
};

use super::{Fold, Folding};

fn folding(category: bool, all_folded: bool) -> Folding {
    let still: Fold = Rc::new(|_| {});
    Folding {
        folded: false,
        all_folded,
        toggle: category.then(|| still.clone()),
        fold_all: still,
    }
}

#[test]
fn a_category_offers_collapse_all_while_one_is_still_open() {
    let open = folding(true, false);
    let shut = folding(true, true);
    assert!(Folding::offers(Some(&open), CollapseCategory));
    assert!(Folding::offers(Some(&open), CollapseAllCategories));
    assert!(Folding::offers(Some(&shut), CollapseCategory));
    assert!(!Folding::offers(Some(&shut), CollapseAllCategories));
    assert!(!Folding::offers(Some(&open), CloseAllFolders));
}

#[test]
fn a_folder_offers_close_all_while_one_is_open() {
    let open = folding(false, false);
    let shut = folding(false, true);
    assert!(Folding::offers(Some(&open), CloseAllFolders));
    assert!(!Folding::offers(Some(&shut), CloseAllFolders));
    assert!(!Folding::offers(Some(&open), CollapseCategory));
    assert!(!Folding::offers(Some(&open), CollapseAllCategories));
}

#[test]
fn nothing_folds_without_a_list_behind_the_menu() {
    for choice in [
        CollapseCategory,
        CollapseAllCategories,
        CloseAllFolders,
        CopyId,
    ] {
        assert!(!Folding::offers(None, choice));
    }
}
