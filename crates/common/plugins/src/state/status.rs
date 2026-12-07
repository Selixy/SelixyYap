use super::Kept;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    NotAdded,
    Missing,
    Added,
    Active,
}

pub fn status(kept: Option<&Kept>) -> Status {
    match kept {
        None | Some(Kept { binary: None, .. }) => Status::NotAdded,
        Some(Kept {
            binary: Some(path), ..
        }) if !path.is_file() => Status::Missing,
        Some(Kept { active: true, .. }) => Status::Active,
        Some(_) => Status::Added,
    }
}
