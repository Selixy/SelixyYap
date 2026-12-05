#[derive(Clone, Debug, PartialEq)]
pub struct Found<I> {
    pub id: String,
    pub name: String,
    pub place: String,
    pub unread: bool,
    pub mentions: u64,
    pub face: Face<I>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Face<I> {
    Avatar(Option<String>),
    Server(Option<String>),
    Icon(I),
}
