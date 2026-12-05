use super::Dropdown;

pub trait MenuHost {
    fn open_menu(&mut self, menu: Dropdown);

    fn close_menu(&mut self);
}
