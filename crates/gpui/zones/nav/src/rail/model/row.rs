use gpui::SharedString;
use selixyyap_core::network::Network;
use selixyyap_nav::Marks;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Preview {
    pub(crate) name: SharedString,
    pub(crate) icon: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Kind {
    Direct,
    Server,
    Group(Network),
    Folder {
        open: bool,
        tint: u32,
        preview: Vec<Preview>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Group {
    pub(crate) tint: u32,
    pub(crate) head: bool,
    pub(crate) last: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Activity {
    pub(crate) voice: Vec<Preview>,
    pub(crate) stream: Vec<Preview>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Tile {
    pub(crate) id: String,
    pub(crate) name: SharedString,
    pub(crate) icon: Option<String>,
    pub(crate) kind: Kind,
    pub(crate) marks: Marks,
    pub(crate) unavailable: bool,
    pub(crate) group: Option<Group>,
    pub(crate) activity: Activity,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Row {
    Divider,
    Tile(Tile),
    Add,
}

impl Row {
    pub(crate) fn same_slot(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Divider, Self::Divider) | (Self::Add, Self::Add) => true,
            (Self::Tile(one), Self::Tile(two)) => {
                one.id == two.id && one.group.is_some() == two.group.is_some()
            }
            _ => false,
        }
    }
}
