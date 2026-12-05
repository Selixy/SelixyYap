use std::{
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

const LINK_QUEUE: &str = "instance-links";

pub(crate) fn queue_link(root: &Path, link: &str) -> std::io::Result<()> {
    let folder = root.join(LINK_QUEUE);
    std::fs::create_dir_all(&folder)?;
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let next = NEXT.fetch_add(1, Ordering::Relaxed);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    let path = folder.join(format!(
        "{stamp:020}-{}-{next:020}.link",
        std::process::id()
    ));
    let waiting = path.with_extension("tmp");
    std::fs::write(&waiting, link)?;
    std::fs::rename(&waiting, &path)
}

pub(crate) fn drain_link_queue(root: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(root.join(LINK_QUEUE)) else {
        return Vec::new();
    };
    let mut paths: Vec<_> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "link")
        })
        .collect();
    paths.sort();
    paths
        .into_iter()
        .filter_map(|path| {
            let link = std::fs::read_to_string(&path).ok()?;
            let _ = std::fs::remove_file(&path);
            let link = link.trim();
            (!link.is_empty() && link.len() <= 4096).then(|| link.to_owned())
        })
        .collect()
}

pub(crate) fn clear_link_queue(root: &Path) {
    let _ = std::fs::remove_dir_all(root.join(LINK_QUEUE));
}
