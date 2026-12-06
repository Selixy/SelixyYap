use std::{
    collections::HashMap,
    fmt::Write as _,
    io::Write,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU8, AtomicU64, Ordering},
    },
};

use sha2::{Digest, Sha256};
use selixyyap_core::runtime::BackgroundRuntime;

use super::{Asset, Release, Source, signature};
use selixyyap_core::i18n::{self, later, tr};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    AppImage { asset: Asset, current: PathBuf },
    Installer { asset: Asset, program: PathBuf },
}

impl Target {
    pub fn asset(&self) -> &Asset {
        match self {
            Target::AppImage { asset, .. } | Target::Installer { asset, .. } => asset,
        }
    }

    pub fn folder(&self) -> PathBuf {
        match self {
            Target::AppImage { current, .. } => current
                .parent()
                .map_or_else(PathBuf::new, Path::to_path_buf),
            Target::Installer { .. } => std::env::temp_dir(),
        }
    }

    fn workspace(&self) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_nanos());
        let name = format!("{WORKSPACE}{}-{nanos}", std::process::id());
        self.folder().join(name)
    }
}

pub const WORKSPACE: &str = ".selixyyap-update-";

pub const MOST: u64 = 1 << 30;

pub fn bound(size: u64) -> u64 {
    if size == 0 {
        return MOST;
    }
    size.saturating_add(size / 8)
        .saturating_add(1 << 20)
        .min(MOST)
}

fn create_private(folder: &Path, name: &str) -> Result<std::fs::File, String> {
    if Path::new(name).file_name() != Some(std::ffi::OsStr::new(name)) {
        return Err(tr("The release names its file oddly, so it wasn't installed.").into());
    }
    let mut builder = std::fs::DirBuilder::new();
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
        builder.mode(0o700);
        options.mode(0o700);
    }
    builder.create(folder).map_err(|error| error.to_string())?;
    options
        .open(folder.join(name))
        .map_err(|error| error.to_string())
}

pub const FLAVOUR: &str = "";

const FLAVOURS: [&str; 1] = ["-full-preview"];

fn of_flavour(name: &str, platform: &str, flavour: &str) -> bool {
    let Some(stem) = name.strip_suffix(platform) else {
        return false;
    };
    let named = FLAVOURS
        .into_iter()
        .find(|known| stem.ends_with(known))
        .unwrap_or("");
    named == flavour
}

pub fn target_for(
    release: &Release,
    source: Source,
    program: &Path,
    appimage: Option<&Path>,
    flavour: &str,
) -> Result<Target, String> {
    let suffix = match source {
        Source::AppImage if cfg!(target_arch = "x86_64") => "-x86_64.AppImage",
        Source::Installer if cfg!(target_arch = "x86_64") => "-windows-x64-setup.exe",
        Source::AppImage | Source::Installer => {
            return Err(tr("There's no download for your system yet.").into());
        }
        Source::Manager(name) => return Err(i18n::fill(tr("{} updates this copy."), &[&tr(name)])),
        Source::Other => {
            return Err(tr(
                "This copy can't update itself. Get the new version from the release page.",
            )
            .into());
        }
    };
    let asset = release
        .assets
        .iter()
        .find(|asset| of_flavour(&asset.name, suffix, flavour))
        .ok_or_else(|| match source {
            Source::Installer => {
                tr("There's no Windows installer for this version yet.").to_owned()
            }
            _ => tr("There's no AppImage for this version yet.").to_owned(),
        })?
        .clone();
    sums_of(release).ok_or(tr("This release doesn't publish SHA256SUMS.txt."))?;
    signature_of(release).ok_or(tr(UNSIGNED))?;
    match source {
        Source::AppImage => {
            let current = appimage
                .ok_or(tr("The AppImage's own path isn't known."))?
                .to_path_buf();
            let folder = current.parent().ok_or(tr("The AppImage has no folder."))?;
            if !writable(folder) {
                return Err(tr("SelixyYap can't write to the AppImage's folder.").into());
            }
            Ok(Target::AppImage { asset, current })
        }
        _ => {
            let folder = program.parent().ok_or(tr("SelixyYap has no folder."))?;
            if !folder.join("unins000.exe").is_file() {
                return Err(tr(
                    "This copy can't update itself. Get the new version from the release page.",
                )
                .into());
            }
            if !writable(folder) {
                return Err(tr("SelixyYap can't write to its own folder.").into());
            }
            Ok(Target::Installer {
                asset,
                program: program.to_path_buf(),
            })
        }
    }
}

pub fn target(release: &Release) -> Result<Target, String> {
    let program = std::env::current_exe().map_err(|error| error.to_string())?;
    let appimage = std::env::var_os("APPIMAGE").map(PathBuf::from);
    let mut source = super::source();
    if cfg!(windows)
        && source == Source::Other
        && program
            .parent()
            .is_some_and(|folder| folder.join("unins000.exe").is_file())
    {
        source = Source::Installer;
    }
    target_for(release, source, &program, appimage.as_deref(), FLAVOUR)
}

fn writable(folder: &Path) -> bool {
    tempfile::Builder::new()
        .prefix(".selixyyap-write-test")
        .tempfile_in(folder)
        .is_ok()
}

fn sums_of(release: &Release) -> Option<&Asset> {
    release
        .assets
        .iter()
        .find(|asset| asset.name == "SHA256SUMS.txt")
}

fn signature_of(release: &Release) -> Option<&Asset> {
    release
        .assets
        .iter()
        .find(|asset| asset.name == signature::FILE)
}

const UNSIGNED: &str = later("This release isn't signed, so it can't be installed from here.");

fn parse_sums(text: &str) -> HashMap<String, String> {
    text.lines()
        .filter_map(|line| {
            let (hash, name) = line.split_once(char::is_whitespace)?;
            let name = name.trim_start().trim_start_matches('*');
            (hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) && !name.is_empty())
                .then(|| (name.to_owned(), hash.to_ascii_lowercase()))
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Starting,
    Downloading,
    Testing,
    Installing,
}

#[derive(Default)]
pub struct Progress {
    stage: AtomicU8,
    done: AtomicU64,
    total: AtomicU64,
}

impl Progress {
    fn stage(&self, stage: Stage) {
        self.stage.store(stage as u8, Ordering::Relaxed);
    }

    pub fn read(&self) -> (Stage, Option<f32>) {
        let stage = match self.stage.load(Ordering::Relaxed) {
            1 => Stage::Downloading,
            2 => Stage::Testing,
            3 => Stage::Installing,
            _ => Stage::Starting,
        };
        let total = self.total.load(Ordering::Relaxed);
        let done = self.done.load(Ordering::Relaxed);
        let fraction = (total > 0).then(|| (done as f64 / total as f64).min(1.0) as f32);
        (stage, fraction)
    }
}

pub(crate) async fn read_limited(
    mut response: reqwest::Response,
    limit: u64,
    too_large: &'static str,
) -> Result<Vec<u8>, String> {
    if response
        .content_length()
        .is_some_and(|length| length > limit)
    {
        return Err(tr(too_large).into());
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| error.without_url().to_string())?
    {
        if (bytes.len() + chunk.len()) as u64 > limit {
            return Err(tr(too_large).into());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

async fn fetch_small(client: &reqwest::Client, url: &str, limit: u64) -> Result<String, String> {
    let response = client
        .get(url)
        .send()
        .await
        .and_then(|response| response.error_for_status())
        .map_err(|error| error.without_url().to_string())?;
    let too_large = later("The release's sums are too large to be right.");
    let bytes = read_limited(response, limit, too_large).await?;
    String::from_utf8(bytes).map_err(|_| tr("The release's sums aren't text.").to_owned())
}

async fn download(
    client: &reqwest::Client,
    url: &str,
    mut file: std::fs::File,
    expected_size: u64,
    progress: &Progress,
) -> Result<String, String> {
    const TOO_LARGE: &str = later("The download is larger than the release said.");
    let limit = bound(expected_size);
    let mut response = client
        .get(url)
        .send()
        .await
        .and_then(|response| response.error_for_status())
        .map_err(|error| error.without_url().to_string())?;
    let length = response.content_length();
    if length.is_some_and(|length| length > limit) {
        return Err(tr(TOO_LARGE).into());
    }
    progress
        .total
        .store(length.unwrap_or(expected_size), Ordering::Relaxed);
    progress.done.store(0, Ordering::Relaxed);
    let mut hasher = Sha256::new();
    let mut written = 0u64;
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| error.without_url().to_string())?
    {
        written += chunk.len() as u64;
        if written > limit {
            return Err(tr(TOO_LARGE).into());
        }
        hasher.update(&chunk);
        file.write_all(&chunk).map_err(|error| error.to_string())?;
        progress
            .done
            .fetch_add(chunk.len() as u64, Ordering::Relaxed);
    }
    file.sync_all().map_err(|error| error.to_string())?;
    Ok(hex(&hasher.finalize()))
}

fn hash_file(path: &Path) -> Result<String, String> {
    let mut file = std::fs::File::open(path).map_err(|error| error.to_string())?;
    let mut hasher = Sha256::new();
    std::io::copy(&mut file, &mut hasher).map_err(|error| error.to_string())?;
    Ok(hex(&hasher.finalize()))
}

fn hex(bytes: &[u8]) -> String {
    let mut hex = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

#[cfg(unix)]
fn smoke_test(program: &Path) -> Result<(), String> {
    let mut child = std::process::Command::new(program)
        .arg("--smoke-test")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|error| i18n::fill(tr("The new version wouldn't start: {}."), &[&error]))?;
    let started = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(_)) => return Err(tr("The new version didn't pass its start-up check.").into()),
            Ok(None) if started.elapsed() > std::time::Duration::from_secs(60) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(tr("The new version's start-up check took too long.").into());
            }
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(100)),
            Err(error) => return Err(error.to_string()),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Prepared {
    #[cfg_attr(not(unix), allow(dead_code))]
    Replaced(PathBuf),
    Installer {
        installer: PathBuf,
        program: PathBuf,
    },
}

pub async fn prepare(
    runtime: &BackgroundRuntime,
    client: &reqwest::Client,
    release: &Release,
    target: &Target,
    progress: Arc<Progress>,
) -> Result<Prepared, String> {
    let workspace = target.workspace();
    let result = prepare_in(runtime, client, release, target, &workspace, &progress).await;
    if result.is_err() || matches!(target, Target::AppImage { .. }) {
        let _ = std::fs::remove_dir_all(&workspace);
    }
    result
}

async fn prepare_in(
    runtime: &BackgroundRuntime,
    client: &reqwest::Client,
    release: &Release,
    target: &Target,
    workspace: &Path,
    progress: &Arc<Progress>,
) -> Result<Prepared, String> {
    let asset = target.asset();
    progress.stage(Stage::Starting);
    let sums = sums_of(release).ok_or(tr("This release doesn't publish SHA256SUMS.txt."))?;
    let signed = signature_of(release).ok_or(tr(UNSIGNED))?;
    let sums = fetch_small(client, &sums.url, 1 << 20).await?;
    let signed = fetch_small(client, &signed.url, signature::LIMIT).await?;
    signature::verify(&signature::KEYS, sums.as_bytes(), &signed, release)?;
    let sums = parse_sums(&sums);
    let expected = sums.get(&asset.name).ok_or_else(|| {
        i18n::fill(
            tr("The download of {} couldn't be verified, so it wasn't installed."),
            &[&asset.name],
        )
    })?;
    progress.stage(Stage::Downloading);
    let file = create_private(workspace, &asset.name)?;
    let part = workspace.join(&asset.name);
    let actual = download(client, &asset.url, file, asset.size, progress).await?;
    if &actual != expected {
        return Err(i18n::fill(
            tr("{} doesn't match the sum the release published."),
            &[&asset.name],
        ));
    }
    match target {
        Target::AppImage { current, .. } => {
            progress.stage(Stage::Testing);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let (new, to, expected) = (part, current.clone(), expected.clone());
                runtime
                    .spawn_blocking(move || {
                        if hash_file(&new)? != expected {
                            return Err(tr("The update changed on disk before it ran.").into());
                        }
                        smoke_test(&new)?;
                        let shared = std::fs::Permissions::from_mode(0o755);
                        std::fs::set_permissions(&new, shared).map_err(|error| error.to_string())?;
                        std::fs::rename(&new, &to).map_err(|error| error.to_string())
                    })
                    .await
                    .map_err(|_| tr("The update stopped partway.").to_owned())??;
                progress.stage(Stage::Installing);
                Ok(Prepared::Replaced(current.clone()))
            }
            #[cfg(not(unix))]
            {
                let _ = (runtime, current);
                Err(tr("AppImages are for Linux.").into())
            }
        }
        Target::Installer { program, .. } => {
            progress.stage(Stage::Installing);
            Ok(Prepared::Installer {
                installer: part,
                program: program.clone(),
            })
        }
    }
}

#[cfg_attr(
    not(windows),
    allow(dead_code, reason = "only Windows runs an installer")
)]
pub fn windows_command(
    installer: &Path,
    program: &Path,
    arguments: &[String],
    log: &Path,
) -> Option<String> {
    let quoted = |path: &Path| {
        let text = path.to_str()?;
        (!text.contains(['"', '%', '\r', '\n'])).then(|| format!("\"{text}\""))
    };
    let (installer, program, log) = (quoted(installer)?, quoted(program)?, quoted(log)?);
    let mut program = program;
    for argument in arguments {
        let argument = quoted(Path::new(argument))?;
        program.push(' ');
        program.push_str(&argument);
    }
    let log_switch = format!("/LOG={log}");
    Some(format!(
        "start \"\" /wait {installer} /SILENT /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS {log_switch} & start \"\" {program} & del /q {installer}"
    ))
}

#[cfg(windows)]
pub fn run_installer(installer: &Path, program: &Path, arguments: &[String]) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let log = installer.with_extension("log");
    let line = windows_command(installer, program, arguments, &log).ok_or(tr(
        "The update's path has a character the installer can't be started with.",
    ))?;
    std::process::Command::new("cmd.exe")
        .args(["/D", "/S", "/C"])
        .raw_arg(format!("\"{line}\""))
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(drop)
        .map_err(|error| error.to_string())
}

#[cfg(not(windows))]
pub fn run_installer(_: &Path, _: &Path, _: &[String]) -> Result<(), String> {
    Err(tr("Installers are for Windows.").into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Version;
    use selixyyap_core::runtime::BackgroundRuntime;

    fn asset(name: &str) -> Asset {
        Asset {
            name: name.into(),
            url: format!("https://example.test/{name}"),
            size: 1,
        }
    }

    fn release() -> Release {
        Release {
            version: Version::parse("0.4.1").unwrap(),
            tag: "v0.4.1".into(),
            page: String::new(),
            notes: String::new(),
            assets: vec![
                asset("SelixyYap-0.4.1-x86_64.AppImage"),
                asset("SelixyYap-0.4.1-x86_64.AppImage.zsync"),
                asset("SelixyYap-0.4.1-windows-x64-setup.exe"),
                asset("SelixyYap-0.4.1-windows-x64.zip"),
                asset("SHA256SUMS.txt"),
                asset("SHA256SUMS.txt.minisig"),
            ],
        }
    }

    #[test]
    fn only_the_installs_that_own_their_files_are_updated() {
        let folder = tempfile::tempdir().unwrap();
        let app = folder.path().join("SelixyYap.AppImage");
        let program = folder.path().join("selixyyap.exe");
        let release = release();
        let reason = |source| {
            target_for(&release, source, &program, Some(&app), "").expect_err("not updated here")
        };
        assert!(reason(Source::Manager("Scoop")).contains("Scoop"));
        assert!(reason(Source::Other).contains("can't update itself"));
        if !cfg!(target_arch = "x86_64") {
            return;
        }
        let target = target_for(&release, Source::AppImage, &program, Some(&app), "").unwrap();
        assert_eq!(target.asset().name, "SelixyYap-0.4.1-x86_64.AppImage");
        assert_eq!(target.folder(), folder.path());
        assert!(
            target_for(&release, Source::AppImage, &program, None, "")
                .unwrap_err()
                .contains("path")
        );
        assert!(
            reason(Source::Installer).contains("can't update itself"),
            "no uninstaller"
        );
        std::fs::write(folder.path().join("unins000.exe"), b"").unwrap();
        let target = target_for(&release, Source::Installer, &program, None, "").unwrap();
        assert_eq!(target.asset().name, "SelixyYap-0.4.1-windows-x64-setup.exe");
        assert_eq!(target.folder(), std::env::temp_dir());
    }

    #[test]
    fn each_flavour_installs_its_own_file_whatever_the_order() {
        let folder = tempfile::tempdir().unwrap();
        let app = folder.path().join("SelixyYap.AppImage");
        let program = folder.path().join("selixyyap.exe");
        std::fs::write(folder.path().join("unins000.exe"), b"").unwrap();
        if !cfg!(target_arch = "x86_64") {
            return;
        }
        let names = [
            "SelixyYap-0.4.1-full-preview-x86_64.AppImage",
            "SelixyYap-0.4.1-x86_64.AppImage",
            "SelixyYap-0.4.1-full-preview-windows-x64-setup.exe",
            "SelixyYap-0.4.1-windows-x64-setup.exe",
            "SHA256SUMS.txt",
            "SHA256SUMS.txt.minisig",
        ];
        for reversed in [false, true] {
            let mut release = release();
            release.assets = names.iter().map(|name| asset(name)).collect();
            if reversed {
                release.assets.reverse();
            }
            let file = |source, flavour| {
                target_for(&release, source, &program, Some(&app), flavour)
                    .map(|target| target.asset().name.clone())
            };
            assert_eq!(
                file(Source::AppImage, "").unwrap(),
                "SelixyYap-0.4.1-x86_64.AppImage"
            );
            assert_eq!(
                file(Source::AppImage, "-full-preview").unwrap(),
                "SelixyYap-0.4.1-full-preview-x86_64.AppImage"
            );
            assert_eq!(
                file(Source::Installer, "").unwrap(),
                "SelixyYap-0.4.1-windows-x64-setup.exe"
            );
            assert_eq!(
                file(Source::Installer, "-full-preview").unwrap(),
                "SelixyYap-0.4.1-full-preview-windows-x64-setup.exe"
            );
        }
        let release = release();
        assert!(
            target_for(
                &release,
                Source::AppImage,
                &program,
                Some(&app),
                "-full-preview"
            )
            .is_err(),
            "the preview never takes the release's AppImage"
        );
    }

    #[test]
    fn a_release_without_its_file_sums_or_signature_is_not_installed() {
        let folder = tempfile::tempdir().unwrap();
        let app = folder.path().join("SelixyYap.AppImage");
        let program = folder.path().join("selixyyap.exe");
        std::fs::write(folder.path().join("unins000.exe"), b"").unwrap();
        if !cfg!(target_arch = "x86_64") {
            return;
        }
        let mut release = release();
        release
            .assets
            .retain(|asset| !asset.name.ends_with("-setup.exe"));
        assert!(
            target_for(&release, Source::Installer, &program, None, "")
                .unwrap_err()
                .contains("no Windows installer")
        );
        release
            .assets
            .retain(|asset| asset.name != "SHA256SUMS.txt.minisig");
        assert!(
            target_for(&release, Source::AppImage, &program, Some(&app), "")
                .unwrap_err()
                .contains("isn't signed")
        );
        release
            .assets
            .retain(|asset| asset.name != "SHA256SUMS.txt");
        assert!(
            target_for(&release, Source::AppImage, &program, Some(&app), "")
                .unwrap_err()
                .contains("SHA256SUMS")
        );
    }

    #[test]
    fn sums_are_read_as_sha256sum_writes_them() {
        let hash = "a".repeat(64);
        let text = format!(
            "{hash}  SelixyYap-1.AppImage\n{hash} *binary.exe\nnot a sum line\n{} short\n{} nothex.bin\n",
            "b".repeat(8),
            "z".repeat(64),
        );
        let sums = parse_sums(&text);
        assert_eq!(sums.len(), 2);
        assert_eq!(sums["SelixyYap-1.AppImage"], hash);
        assert_eq!(sums["binary.exe"], hash);
    }

    #[test]
    fn the_windows_command_quotes_every_path_and_refuses_odd_ones() {
        let line = windows_command(
            Path::new(r"C:\Temp\selixyyap-update\Setup.exe"),
            Path::new(r"C:\Users\Jörg Müller\AppData\Local\Programs\SelixyYap\selixyyap.exe"),
            &[],
            Path::new(r"C:\Temp\selixyyap-update\Setup.log"),
        )
        .unwrap();
        assert_eq!(
            line,
            "start \"\" /wait \"C:\\Temp\\selixyyap-update\\Setup.exe\" /SILENT /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS /LOG=\"C:\\Temp\\selixyyap-update\\Setup.log\" & start \"\" \"C:\\Users\\Jörg Müller\\AppData\\Local\\Programs\\SelixyYap\\selixyyap.exe\" & del /q \"C:\\Temp\\selixyyap-update\\Setup.exe\""
        );
        for odd in [r"C:\100%\selixyyap.exe", "C:\\a\"b\\selixyyap.exe"] {
            assert_eq!(
                windows_command(Path::new("s.exe"), Path::new(odd), &[], Path::new("s.log")),
                None
            );
        }
        let line = windows_command(
            Path::new("s.exe"),
            Path::new("y.exe"),
            &["--data-dir".into(), r"D:\My data".into()],
            Path::new("s.log"),
        )
        .unwrap();
        assert!(
            line.contains(r#"start "" "y.exe" "--data-dir" "D:\My data" & del"#),
            "{line}"
        );
        assert_eq!(
            windows_command(
                Path::new("s.exe"),
                Path::new("y.exe"),
                &["100%".into()],
                Path::new("s.log")
            ),
            None
        );
    }

    fn serve(files: Vec<(&'static str, Vec<u8>)>) -> String {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { return };
                let mut request = [0u8; 2048];
                let read = stream.read(&mut request).unwrap_or(0);
                let request = String::from_utf8_lossy(&request[..read]);
                let path = request
                    .split_whitespace()
                    .nth(1)
                    .unwrap_or("/")
                    .trim_start_matches('/')
                    .to_owned();
                match files.iter().find(|(name, _)| *name == path) {
                    Some((_, body)) => {
                        let _ = write!(
                            stream,
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            body.len()
                        );
                        let _ = stream.write_all(body);
                    }
                    None => {
                        let _ = stream.write_all(
                            b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                        );
                    }
                }
            }
        });
        format!("http://{address}")
    }

    static INSTALLER_FOLDER: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn client() -> reqwest::Client {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        reqwest::Client::new()
    }

    fn sha(bytes: &[u8]) -> String {
        super::hex(&Sha256::digest(bytes))
    }

    fn signed(name: &str) -> Vec<u8> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src/testdata")
            .join(format!("{name}.minisig"));
        std::fs::read(path).unwrap()
    }

    #[test]
    fn a_release_without_its_own_signature_is_not_downloaded() {
        let _turn = INSTALLER_FOLDER.lock().unwrap_or_else(|e| e.into_inner());
        let runtime = BackgroundRuntime::new().unwrap();
        runtime.block_on(async {
            let new = b"#!/bin/sh\nexit 0\n".to_vec();
            let name = "SelixyYap-0.4.1-windows-x64-setup.exe";
            let sums = format!("{}  {name}\n", sha(&new)).into_bytes();
            for (signature, error) in [
                (Some(b"".to_vec()), "doesn't check out"),
                (Some(signed("nightly-as-stable")), "doesn't check out"),
                (None, "404"),
            ] {
                let mut files = vec![(name, new.clone()), ("SHA256SUMS.txt", sums.clone())];
                files.extend(signature.map(|body| ("SHA256SUMS.txt.minisig", body)));
                let release = served_release(&serve(files));
                let folder = tempfile::tempdir().unwrap();
                let target = Target::Installer {
                    asset: release
                        .assets
                        .iter()
                        .find(|asset| asset.name == name)
                        .unwrap()
                        .clone(),
                    program: folder.path().join("selixyyap.exe"),
                };
                let progress = Arc::new(Progress::default());
                let result = prepare(&runtime, &client(), &release, &target, progress.clone())
                    .await
                    .unwrap_err();
                assert!(result.contains(error), "{result}");
                assert_eq!(progress.read().0, Stage::Starting, "nothing was downloaded");
                assert_eq!(leftovers(&target), 0);
            }
        });
    }

    #[test]
    fn a_download_is_bounded_and_lands_in_a_folder_of_its_own() {
        assert_eq!(bound(0), MOST);
        assert_eq!(bound(8 << 20), (9 << 20) + (1 << 20));
        assert_eq!(bound(u64::MAX), MOST);
        let folder = tempfile::tempdir().unwrap();
        let workspace = folder.path().join(".selixyyap-update-test");
        create_private(&workspace, "SelixyYap.AppImage").unwrap();
        assert!(create_private(&workspace, "SelixyYap.AppImage").is_err());
        let other = folder.path().join(".selixyyap-update-other");
        assert!(create_private(&other, "../SelixyYap.AppImage").is_err());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode();
            assert_eq!(mode(&workspace) & 0o777, 0o700);
            assert_eq!(mode(&workspace.join("SelixyYap.AppImage")) & 0o777, 0o700);
        }
    }

    fn leftovers(target: &Target) -> usize {
        std::fs::read_dir(target.folder())
            .unwrap()
            .flatten()
            .filter(|entry| entry.file_name().to_string_lossy().starts_with(WORKSPACE))
            .count()
    }

    fn served_release(base: &str) -> Release {
        let mut release = release();
        for asset in &mut release.assets {
            asset.url = format!("{base}/{}", asset.name);
        }
        release
    }

    #[test]
    fn a_download_that_matches_its_sum_is_installed() {
        let _turn = INSTALLER_FOLDER.lock().unwrap_or_else(|e| e.into_inner());
        let runtime = BackgroundRuntime::new().unwrap();
        runtime.block_on(matching_download(&runtime));
    }

    async fn matching_download(runtime: &BackgroundRuntime) {
        let new = b"#!/bin/sh\nexit 0\n".to_vec();
        let name = "SelixyYap-0.4.1-windows-x64-setup.exe";
        let sums = format!("{}  {name}\n", sha(&new)).into_bytes();
        let base = serve(vec![
            ("SelixyYap-0.4.1-windows-x64-setup.exe", new.clone()),
            ("SHA256SUMS.txt", sums),
            ("SHA256SUMS.txt.minisig", signed("installer")),
        ]);
        let release = served_release(&base);
        let folder = tempfile::tempdir().unwrap();
        let program = folder.path().join("selixyyap.exe");
        let target = Target::Installer {
            asset: release
                .assets
                .iter()
                .find(|asset| asset.name == name)
                .unwrap()
                .clone(),
            program: program.clone(),
        };
        let progress = Arc::new(Progress::default());
        let prepared = prepare(runtime, &client(), &release, &target, progress.clone())
            .await
            .unwrap();
        let Prepared::Installer { installer, .. } = prepared else {
            panic!("an installer was expected");
        };
        assert_eq!(std::fs::read(&installer).unwrap(), new);
        let (stage, fraction) = progress.read();
        assert_eq!(stage, Stage::Installing);
        assert_eq!(fraction, Some(1.0));
        let _ = std::fs::remove_dir_all(installer.parent().unwrap());
    }

    #[test]
    fn a_download_that_does_not_match_leaves_nothing_behind() {
        let _turn = INSTALLER_FOLDER.lock().unwrap_or_else(|e| e.into_inner());
        let runtime = BackgroundRuntime::new().unwrap();
        runtime.block_on(mismatched_download(&runtime));
    }

    async fn mismatched_download(runtime: &BackgroundRuntime) {
        let name = "SelixyYap-0.4.1-windows-x64-setup.exe";
        let sums = format!("{}  {name}\n", sha(b"what was published")).into_bytes();
        let base = serve(vec![
            (
                "SelixyYap-0.4.1-windows-x64-setup.exe",
                b"something else".to_vec(),
            ),
            ("SHA256SUMS.txt", sums),
            ("SHA256SUMS.txt.minisig", signed("mismatched")),
        ]);
        let release = served_release(&base);
        let folder = tempfile::tempdir().unwrap();
        let target = Target::Installer {
            asset: release
                .assets
                .iter()
                .find(|a| a.name == name)
                .unwrap()
                .clone(),
            program: folder.path().join("selixyyap.exe"),
        };
        let error = prepare(
            runtime,
            &client(),
            &release,
            &target,
            Arc::new(Progress::default()),
        )
        .await
        .unwrap_err();
        assert!(error.contains("doesn't match"), "{error}");
        assert_eq!(leftovers(&target), 0);
        let base = serve(vec![
            ("SelixyYap-0.4.1-windows-x64-setup.exe", b"x".to_vec()),
            ("SHA256SUMS.txt", b"".to_vec()),
            ("SHA256SUMS.txt.minisig", signed("empty")),
        ]);
        let release = served_release(&base);
        let error = prepare(
            runtime,
            &client(),
            &release,
            &target,
            Arc::new(Progress::default()),
        )
        .await
        .unwrap_err();
        assert!(error.contains("couldn't be verified"), "{error}");
    }

    #[cfg(unix)]
    #[test]
    fn an_appimage_that_runs_replaces_the_old_one_and_one_that_does_not_is_dropped() {
        let runtime = BackgroundRuntime::new().unwrap();
        runtime.block_on(appimage_download(&runtime));
    }

    #[cfg(unix)]
    async fn appimage_download(runtime: &BackgroundRuntime) {
        use std::os::unix::fs::PermissionsExt;
        if !cfg!(target_arch = "x86_64") {
            return;
        }
        let name = "SelixyYap-0.4.1-x86_64.AppImage";
        let folder = tempfile::tempdir().unwrap();
        let current = folder.path().join("SelixyYap.AppImage");
        std::fs::write(&current, b"old").unwrap();
        for (script, works, signature) in [
            (&b"#!/bin/sh\nexit 0\n"[..], true, "appimage-works"),
            (&b"#!/bin/sh\nexit 3\n"[..], false, "appimage-fails"),
        ] {
            let sums = format!("{}  {name}\n", sha(script)).into_bytes();
            let base = serve(vec![
                ("SelixyYap-0.4.1-x86_64.AppImage", script.to_vec()),
                ("SHA256SUMS.txt", sums),
                ("SHA256SUMS.txt.minisig", signed(signature)),
            ]);
            let release = served_release(&base);
            let target = Target::AppImage {
                asset: release
                    .assets
                    .iter()
                    .find(|a| a.name == name)
                    .unwrap()
                    .clone(),
                current: current.clone(),
            };
            let result = prepare(
                runtime,
                &client(),
                &release,
                &target,
                Arc::new(Progress::default()),
            )
            .await;
            assert_eq!(leftovers(&target), 0);
            if works {
                assert_eq!(result, Ok(Prepared::Replaced(current.clone())));
                assert_eq!(std::fs::read(&current).unwrap(), script);
                assert_eq!(
                    std::fs::metadata(&current).unwrap().permissions().mode() & 0o111,
                    0o111
                );
            } else {
                assert!(result.unwrap_err().contains("start-up check"));
                assert_ne!(std::fs::read(&current).unwrap(), script);
            }
        }
    }
}
