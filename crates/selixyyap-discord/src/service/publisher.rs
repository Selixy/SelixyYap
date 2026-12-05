use std::{pin::Pin, sync::Arc};

use tokio::{
    sync::watch,
    time::{Duration, Instant, Sleep},
};

use super::{Snapshot, member_lists::MemberLists, tracker::Tracker};

const PUBLISH_GAP: Duration = Duration::from_millis(100);

pub(super) struct Publisher {
    snapshots: watch::Sender<Arc<Snapshot>>,
    stale: bool,
    published: Instant,
    at: Pin<Box<Sleep>>,
}

impl Publisher {
    pub(super) fn new(snapshots: watch::Sender<Arc<Snapshot>>) -> Self {
        Self {
            snapshots,
            stale: false,
            published: Instant::now(),
            at: Box::pin(tokio::time::sleep(Duration::ZERO)),
        }
    }

    pub(super) fn changed(&mut self) {
        if !self.stale {
            self.stale = true;
            self.at
                .as_mut()
                .reset((self.published + PUBLISH_GAP).max(Instant::now()));
        }
    }

    pub(super) fn stale(&self) -> bool {
        self.stale
    }

    pub(super) async fn due(&mut self) {
        self.at.as_mut().await;
    }

    pub(super) fn publish(&mut self, tracker: &mut Tracker, lists: &MemberLists) {
        let mut snapshot = tracker.snapshot();
        snapshot.listed = lists.listed();
        self.snapshots.send_replace(Arc::new(snapshot));
        self.published = Instant::now();
        self.stale = false;
    }
}
