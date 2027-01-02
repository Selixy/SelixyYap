mod about;
mod saved;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Network {
    #[default]
    Discord,
    Plugin(u8),
}
