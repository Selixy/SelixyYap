use selixyyap_model::chat::Ban;

pub const BANS_BATCH: usize = 1000;
pub const BANS_PER_PAGE: usize = 100;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BanInput {
    Query(String),
    Search,
    Page(usize),
    Open(String),
    Close,
    Unban,
}

#[derive(Clone, Debug, Default)]
pub struct BansPage {
    pub bans: Vec<Ban>,
    pub more: bool,
    after: Option<String>,
    pub fetching: bool,
    pub page: usize,
    pub query: String,
    pub search: Option<String>,
    pub open: Option<String>,
    pub unbanning: bool,
    pub open_error: Option<String>,
}

impl BansPage {
    pub(super) fn new(bans: Vec<Ban>) -> Self {
        Self {
            more: bans.len() == BANS_BATCH,
            after: bans.last().map(|ban| ban.user.id.clone()),
            bans,
            ..Default::default()
        }
    }

    pub fn shown(&self) -> Vec<&Ban> {
        let Some(search) = &self.search else {
            return self.bans.iter().collect();
        };
        let (ids, names) = split(search);
        let name = names.first().map(|name| name.to_lowercase());
        self.bans
            .iter()
            .filter(|ban| {
                let user = &ban.user;
                ids.contains(&user.id.as_str())
                    || name.as_ref().is_some_and(|name| {
                        user.name.to_lowercase().contains(name)
                            || user
                                .username
                                .as_ref()
                                .is_some_and(|username| username.to_lowercase().contains(name))
                    })
            })
            .collect()
    }

    fn may_have_more(&self) -> bool {
        self.more && self.search.is_none()
    }

    pub fn pages(&self) -> usize {
        let shown = self.shown().len();
        shown.div_ceil(BANS_PER_PAGE) + usize::from(self.may_have_more())
    }

    pub fn on_page(&self) -> Vec<&Ban> {
        self.shown()
            .into_iter()
            .skip(self.page * BANS_PER_PAGE)
            .take(BANS_PER_PAGE)
            .collect()
    }

    pub(super) fn go(&mut self, page: usize) -> Option<String> {
        if page >= self.pages() {
            return None;
        }
        self.page = page;
        let past = (page + 1) * BANS_PER_PAGE > self.shown().len();
        if past && self.may_have_more() && !self.fetching {
            self.fetching = true;
            return self.after.clone();
        }
        None
    }

    pub(super) fn search(&mut self) -> Option<String> {
        let query = self.query.trim().to_owned();
        self.page = 0;
        if query.is_empty() {
            self.search = None;
            return None;
        }
        if self.fetching {
            return None;
        }
        self.search = Some(query.clone());
        self.fetching = true;
        Some(query)
    }

    pub(super) fn write(&mut self, query: String) {
        if query.trim().is_empty() && self.search.is_some() {
            self.search = None;
            self.page = 0;
        }
        self.query = query;
    }

    pub(super) fn take(&mut self, bans: Vec<Ban>, searched: bool) {
        self.fetching = false;
        if !searched {
            self.more = bans.len() == BANS_BATCH;
            if let Some(last) = bans.last() {
                self.after = Some(last.user.id.clone());
            }
        }
        for ban in bans {
            self.add(ban);
        }
    }

    fn add(&mut self, ban: Ban) {
        if !self.bans.iter().any(|known| known.user.id == ban.user.id) {
            self.bans.push(ban);
        }
    }

    pub(super) fn follow(&mut self, ban: Ban, banned: bool) {
        if banned {
            self.add(ban);
            return;
        }
        self.bans.retain(|known| known.user.id != ban.user.id);
        if self.open.as_ref() == Some(&ban.user.id) {
            self.close();
        }
        self.page = self.page.min(self.pages().saturating_sub(1));
    }

    pub fn open_ban(&self) -> Option<&Ban> {
        let open = self.open.as_ref()?;
        self.bans.iter().find(|ban| ban.user.id == *open)
    }

    pub(super) fn close(&mut self) {
        self.open = None;
        self.unbanning = false;
        self.open_error = None;
    }
}

fn split(query: &str) -> (Vec<&str>, Vec<&str>) {
    query
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .partition(|part| {
            (17..=19).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_digit())
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use selixyyap_model::chat::RoleMember;

    fn ban(id: &str, name: &str, username: Option<&str>) -> Ban {
        Ban {
            user: RoleMember {
                id: id.into(),
                name: name.into(),
                username: username.map(str::to_owned),
                avatar: String::new(),
            },
            reason: None,
        }
    }

    #[test]
    fn a_full_batch_offers_a_page_past_it_which_fetches_the_next() {
        let bans: Vec<Ban> = (0..BANS_BATCH)
            .map(|n| ban(&n.to_string(), "someone", None))
            .collect();
        let mut page = BansPage::new(bans);
        assert_eq!(page.pages(), 11);
        assert_eq!(page.on_page().len(), BANS_PER_PAGE);
        assert_eq!(page.go(9), None);
        page.take(vec![ban("5000", "found", None)], true);
        assert_eq!(page.go(10), Some("999".into()));
        assert_eq!(page.go(10), None, "once");
        page.take(vec![ban("1000", "last", None)], false);
        assert!(!page.more);
        assert_eq!(page.pages(), 11);
        assert_eq!(page.on_page().len(), 2);
    }

    #[test]
    fn a_search_filters_by_the_first_name_and_every_id() {
        let mut page = BansPage::new(vec![
            ban("1", "Mallory", Some("mal")),
            ban("123456789012345678", "trent", None),
            ban("3", "Eve", Some("eavesdrop")),
        ]);
        page.write("MAL, 123456789012345678, eve".into());
        assert_eq!(page.search(), Some("MAL, 123456789012345678, eve".into()));
        let names: Vec<&str> = page
            .shown()
            .iter()
            .map(|ban| ban.user.name.as_str())
            .collect();
        assert_eq!(names, ["Mallory", "trent"], "only the first name counts");
        page.take(vec![ban("3", "Eve", None), ban("4", "Malcolm", None)], true);
        assert_eq!(page.shown().len(), 3);
        page.write(String::new());
        assert_eq!(page.shown().len(), 4);
    }
}
