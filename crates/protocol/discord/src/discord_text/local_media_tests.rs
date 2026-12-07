use selixyyap_model::chat::Pixels;

use super::{
    local_media::{self, Media},
    open_channel::*,
    *,
};

fn attachment(url: &str) -> selixyyap_discord::message::Attachment {
    selixyyap_discord::message::Attachment {
        id: None,
        name: "a.png".into(),
        size: Some(4),
        url: url.into(),
        image: true,
        dimensions: Some((1, 1)),
        preview_url: Some(url.into()),
        view_url: None,
        still_url: None,
        video_url: None,
        link_url: None,
        animated: false,
        shown: Default::default(),
        spoiler: false,
        description: None,
    }
}

fn pending(picture: Arc<Picture>) -> Pending {
    let file = PendingFile {
        path: "a.png".into(),
        name: "a.png".into(),
        size: 4,
        spoiler: false,
        media: Some(Media::Image),
        dimensions: Some((1, 1)),
        picture: Some(picture),
    };
    Pending {
        nonce: "100".into(),
        body: String::new(),
        reply: None,
        options: Default::default(),
        files: vec![file],
        ..Default::default()
    }
}

#[test]
fn pictures_and_videos_show_and_other_files_keep_their_card() {
    assert_eq!(local_media::media("a.PNG"), Some(Media::Image));
    assert_eq!(local_media::media("a.webp"), Some(Media::Image));
    assert_eq!(local_media::media("a.mp4"), Some(Media::Video));
    assert_eq!(local_media::media("a.pdf"), None);
    assert_eq!(local_media::media("png"), None);
}

#[test]
fn a_local_picture_is_decoded_at_preview_size_with_its_own_size() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("wide.png");
    image::RgbaImage::new(1100, 500).save(&path).unwrap();
    assert_eq!(
        local_media::dimensions(&path, Some(Media::Image)),
        Some((1100, 500))
    );
    let (side, picture) = local_media::preview(&path, Media::Image).unwrap();
    assert_eq!(side, (1100, 500));
    assert_eq!((picture.width, picture.height), (550, 250));
}

#[test]
fn a_sent_picture_stays_until_discord_s_preview_comes() {
    let url = "https://media.example/a.png";
    let picture = Arc::new(Picture {
        width: 1,
        height: 1,
        rgba: Pixels::new(1, 1, vec![0; 4]),
        animation: None,
    });
    let mut open = OpenChannel::new("discord:10:11").unwrap();
    open.sent.insert("100".into());
    open.pending.push(pending(Arc::clone(&picture)));
    let mut sent = Message {
        id: "9".into(),
        channel_id: "11".into(),
        nonce: Some("100".into()),
        ..Default::default()
    };
    sent.attachments.push(attachment(url));
    assert_eq!(open.sent("100", Ok(sent)), None);
    assert!(open.pending.is_empty());
    assert!(open.handover.contains_key("100"));
    open.requested.insert(url.into());
    open.picture(url.into(), Some(picture));
    assert!(open.handover.is_empty());
}

#[tokio::test]
async fn an_upload_shows_its_progress_and_cancelling_stops_it() {
    let picture = Arc::new(Picture {
        width: 1,
        height: 1,
        rgba: Pixels::new(1, 1, vec![0; 4]),
        animation: None,
    });
    let mut open = OpenChannel::new("discord:10:11").unwrap();
    let task = tokio::spawn(std::future::pending::<()>());
    open.pending.push(Pending {
        sending: Some(task.abort_handle()),
        ..pending(picture)
    });
    assert!(open.uploading("100", 3));
    let upload = open.pending[0].upload().unwrap();
    assert_eq!((upload.sent, upload.total), (3, 4));
    assert!(open.cancel("n:100"));
    assert!(open.pending.is_empty());
    assert!(task.await.unwrap_err().is_cancelled());
}
