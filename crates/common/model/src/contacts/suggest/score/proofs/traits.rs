use super::{
    super::weights::FIRST_NAME_LETTERS,
    normalize::{number, plain},
    proof::Proof,
};

#[derive(Clone, Debug, Default)]
pub struct Traits {
    phone: Option<String>,
    name: String,
}

impl Traits {
    pub fn of(id: &str, name: &str) -> Self {
        let tail = id.rsplit(':').next().unwrap_or_default();
        let id = tail.split('@').next().unwrap_or_default();
        let phone = number(id).or_else(|| number(name));
        let name = if number(name).is_some() {
            String::new()
        } else {
            plain(name)
        };
        Self { phone, name }
    }

    fn first_name(&self) -> &str {
        self.name.split(' ').next().unwrap_or_default()
    }
}

pub fn compare(left: &Traits, right: &Traits) -> Vec<Proof> {
    let mut found = Vec::new();
    if left.phone.is_some() && left.phone == right.phone {
        found.push(Proof::Phone);
    }
    if !left.name.is_empty() && left.name == right.name {
        found.push(Proof::Name);
    } else if left.first_name().chars().count() >= FIRST_NAME_LETTERS
        && left.first_name() == right.first_name()
    {
        found.push(Proof::FirstName);
    }
    found
}
