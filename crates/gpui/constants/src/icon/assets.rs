use std::{borrow::Cow, fs, path::PathBuf};

use gpui::{AssetSource, Result, SharedString};

use super::name::Icon;

#[derive(Default)]
pub struct Assets {
    fetched: Option<PathBuf>,
}

impl Assets {
    pub fn over(fetched: PathBuf) -> Self {
        Self {
            fetched: Some(fetched),
        }
    }
}

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let Some(icon) = Icon::ALL.iter().find(|icon| icon.path() == path) else {
            return Ok(None);
        };
        let own = self
            .fetched
            .as_ref()
            .and_then(|folder| fs::read(folder.join(path)).ok());
        Ok(Some(match own {
            Some(bytes) => Cow::Owned(bytes),
            None => Cow::Borrowed(icon.bytes()),
        }))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(Icon::ALL
            .iter()
            .filter(|icon| icon.path().starts_with(path))
            .map(|icon| icon.path().into())
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use gpui::AssetSource;

    use super::{Assets, Icon};

    #[test]
    fn a_fetched_icon_takes_the_place_of_ours() {
        let folder = std::env::temp_dir().join("selixyyap-fetched-icons");
        fs::create_dir_all(folder.join("icons")).unwrap();
        fs::write(folder.join(Icon::Trash2.path()), b"fetched").unwrap();
        let assets = Assets::over(folder.clone());
        let load = |icon: Icon| assets.load(icon.path()).unwrap().unwrap();

        assert_eq!(load(Icon::Trash2).as_ref(), b"fetched");
        assert_eq!(load(Icon::Link).as_ref(), Icon::Link.bytes());

        fs::remove_dir_all(folder).unwrap();
    }
}
