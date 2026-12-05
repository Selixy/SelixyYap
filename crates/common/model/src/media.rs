use std::{path::PathBuf, sync::Arc};

use crate::chat::Picture;

#[derive(Clone)]
pub enum Media {
    Loading,
    Failed,
    Ready {
        path: PathBuf,
        preview: Option<Arc<Picture>>,
    },
}
