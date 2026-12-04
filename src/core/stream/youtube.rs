use crate::config::{app_data_dir, atomic_write};
use crate::core::queue::ResolveKey;
use crate::core::stream::http_source::signed_expiry;
use crate::core::stream::radio::search_radio_stations;
use crate::core::stream::youtube_helper::{
    Helper, HelperError, bundled_ejs, find_yt_dlp, run_yt_dlp_with_auth,
};
use crate::core::types::{RadioStation, TrackSource, YtTrackItem};
use crate::core::ytm::model::YtmCapabilities;
use crate::core::ytm::{innertube, model::valid_video_id, session::Session};
use crossbeam_channel::{Receiver, Sender, bounded};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[cfg(windows)]
pub const YT_DLP_BIN_NAME: &str = "yt-dlp.exe";
#[cfg(not(windows))]
pub const YT_DLP_BIN_NAME: &str = "yt-dlp";

#[cfg(windows)]
const YT_DLP_RELEASE_URL: &str =
    "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe";
#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
const YT_DLP_RELEASE_URL: &str =
    "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_linux_aarch64";
#[cfg(all(target_os = "linux", not(target_arch = "aarch64")))]
const YT_DLP_RELEASE_URL: &str =
    "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_linux";
#[cfg(all(not(windows), not(target_os = "linux")))]
const YT_DLP_RELEASE_URL: &str = "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp";

#[derive(Clone)]
pub enum StreamRequest {
    YtDownload {
        item: YtTrackItem,
        dest_dir: PathBuf,
        session: Session,
        generation: u64,
        job: u64,
        cancel: Arc<AtomicBool>,
    },
    YtProbeHelper,
    YtInstallHelper,
    RadioSearch {
        query: String,
    },
}

#[derive(Debug, Clone)]
pub enum StreamResult {
    YtDownload {
        generation: u64,
        job: u64,
        result: Result<DownloadedFile, String>,
    },
    YtHelperProbed(YtmCapabilities),
    YtHelperInstalled(YtmCapabilities),
    YtHelperFailed(String),
    RadioSearchFailed(String),
    RadioSearchDone(Vec<RadioStation>),
}

#[derive(Debug, Clone)]
pub struct DownloadedFile {
    pub path: PathBuf,
    pub already_present: bool,
}

fn helper_capabilities() -> YtmCapabilities {
    let deadline = Instant::now() + Duration::from_secs(8);
    let Ok(helper) = find_yt_dlp(deadline, &|| false) else {
        return YtmCapabilities::default();
    };
    let helper = helper.with_runtime(deadline, &|| false);
    let runtime = helper
        .runtime
        .as_ref()
        .map(|runtime| format!("{} {}", runtime.name, runtime.version));
    let ejs = bundled_ejs(&helper, deadline);
    YtmCapabilities {
        helper: true,
        helper_version: Some(helper.version),
        runtime,
        ejs,
        checking: false,
    }
}

pub fn spawn_stream_worker() -> (Sender<StreamRequest>, Receiver<StreamResult>) {
    let (req_tx, req_rx) = bounded::<StreamRequest>(32);
    let (res_tx, res_rx) = bounded::<StreamResult>(32);

    std::thread::Builder::new()
        .name("stream-worker".into())
        .spawn(move || {
            while let Ok(req) = req_rx.recv() {
                let res = match req {
                    StreamRequest::YtDownload {
                        item,
                        dest_dir,
                        session,
                        generation,
                        job,
                        cancel,
                    } => {
                        let tx = res_tx.clone();
                        let spawn = std::thread::Builder::new()
                            .name("youtube-download".into())
                            .spawn(move || {
                                let result = yt_download(&item, &dest_dir, &session, &|| {
                                    cancel.load(Ordering::Acquire) || !session.active()
                                });
                                let _ = tx.send(StreamResult::YtDownload {
                                    generation,
                                    job,
                                    result,
                                });
                            });
                        if spawn.is_ok() {
                            continue;
                        }
                        StreamResult::YtDownload {
                            generation,
                            job,
                            result: Err("Не удалось запустить скачивание".into()),
                        }
                    }
                    StreamRequest::YtProbeHelper => {
                        StreamResult::YtHelperProbed(helper_capabilities())
                    }
                    StreamRequest::YtInstallHelper => install_yt_dlp_helper(),
                    StreamRequest::RadioSearch { query } => match search_radio_stations(&query) {
                        Ok(list) => StreamResult::RadioSearchDone(list),
                        Err(e) => StreamResult::RadioSearchFailed(e),
                    },
                };
                let _ = res_tx.send(res);
            }
        })
        .ok();

    (req_tx, res_rx)
}

#[derive(Debug, Clone)]
pub struct ResolvedSource {
    pub item: YtTrackItem,
    pub source: TrackSource,
    pub duration_ms: Option<u64>,
    pub fetched_at: Instant,
}

const CACHE_CAPACITY: usize = 256;
const DEFAULT_URL_TTL: Duration = Duration::from_secs(15 * 60);
const URL_MARGIN_SECS: u64 = 60;

#[derive(Default)]
pub struct ResolvedCache {
    entries: HashMap<String, (ResolvedSource, SystemTime)>,
}

impl ResolvedSource {
    fn signed_deadline(&self) -> Option<SystemTime> {
        let TrackSource::HttpVod { url, .. } = &self.source else {
            return None;
        };
        signed_expiry(url)?
            .checked_sub(Duration::from_secs(URL_MARGIN_SECS))
            .or(Some(UNIX_EPOCH))
    }

    pub fn url_is_fresh(&self) -> bool {
        self.signed_deadline()
            .is_none_or(|deadline| deadline > SystemTime::now())
    }
}

impl ResolvedCache {
    pub fn get(&mut self, id: &str, now: SystemTime) -> Option<ResolvedSource> {
        let (resolved, expires_at) = self.entries.get(id)?;
        if *expires_at > now {
            return Some(resolved.clone());
        }
        self.entries.remove(id);
        None
    }

    pub fn invalidate(&mut self, id: &str, rejected: &TrackSource) {
        let TrackSource::HttpVod { url: rejected, .. } = rejected else {
            return;
        };
        if self.entries.get(id).is_some_and(|(resolved, _)| {
            matches!(&resolved.source, TrackSource::HttpVod { url, .. } if url == rejected)
        }) {
            self.entries.remove(id);
        }
    }

    pub fn insert(&mut self, resolved: &ResolvedSource, now: SystemTime) {
        let deadline = resolved.signed_deadline().unwrap_or(now + DEFAULT_URL_TTL);
        if deadline <= now {
            return;
        }
        if self.entries.len() >= CACHE_CAPACITY
            && !self.entries.contains_key(&resolved.item.id)
            && let Some(id) = self
                .entries
                .iter()
                .min_by_key(|(_, (_, expiry))| expiry)
                .map(|(id, _)| id.clone())
        {
            self.entries.remove(&id);
        }
        self.entries
            .insert(resolved.item.id.clone(), (resolved.clone(), deadline));
    }
}

#[derive(Default)]
pub struct CancelOnDrop(Arc<AtomicBool>);

impl CancelOnDrop {
    pub fn flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.0)
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }

    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }
}

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.cancel();
    }
}

pub struct ResolveRequest {
    pub key: ResolveKey,
    pub item: YtTrackItem,
    pub force_refresh: bool,
    pub cancel: Arc<AtomicBool>,
    pub session: Session,
}

pub struct ResolveResponse {
    pub key: ResolveKey,
    pub result: Result<ResolvedSource, String>,
}

pub fn spawn_resolver(name: &str, responses: Sender<ResolveResponse>) -> Sender<ResolveRequest> {
    let (tx, rx) = bounded::<ResolveRequest>(8);
    std::thread::Builder::new()
        .name(name.into())
        .spawn(move || {
            let agent = innertube::player_agent();
            while let Ok(mut request) = rx.recv() {
                // Newer work supersedes pending work in this lane.
                while let Ok(newer) = rx.try_recv() {
                    request = newer;
                }
                let cancelled =
                    || request.cancel.load(Ordering::Acquire) || !request.session.active();
                if cancelled() {
                    continue;
                }
                let result = yt_resolve(
                    &request.item,
                    request.force_refresh,
                    &request.session,
                    cancelled,
                    || innertube::fetch_player(&agent, &request.item.id),
                );
                if cancelled() {
                    continue;
                }
                if responses
                    .send(ResolveResponse {
                        key: request.key,
                        result,
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .expect("Не удалось запустить resolver YouTube");
    tx
}

fn yt_resolve(
    item: &YtTrackItem,
    force_refresh: bool,
    session: &Session,
    cancelled: impl Fn() -> bool,
    fetch_player: impl Fn() -> Option<Value>,
) -> Result<ResolvedSource, String> {
    if !valid_video_id(&item.id) {
        return Err("Некорректный идентификатор видео YouTube".into());
    }
    let deadline = Instant::now() + Duration::from_secs(30);
    let try_direct = || {
        if session.cookies().is_some() || cancelled() {
            return None;
        }
        let root = fetch_player()?;
        if cancelled() {
            return None;
        }
        let audio = innertube::direct_audio(&root)?;
        let mut item = item.clone();
        let details = &root["videoDetails"];
        if item.title.starts_with("YouTube · ")
            && let Some(title) = details["title"].as_str()
        {
            item.title = title.into();
        }
        if matches!(item.artist.as_str(), "YouTube" | "YouTube Music")
            && let Some(author) = details["author"].as_str()
        {
            item.artist = author.replace(" - Topic", "");
        }
        item.thumbnail = item.thumbnail.or_else(|| {
            details
                .pointer("/thumbnail/thumbnails")?
                .as_array()?
                .last()?["url"]
                .as_str()
                .map(str::to_owned)
        });
        item.duration_ms = Some(audio.duration_ms);
        let resolved = ResolvedSource {
            source: TrackSource::HttpVod {
                url: audio.url.into(),
                ext: audio.ext.into(),
                headers: vec![("User-Agent".into(), innertube::PLAYER_USER_AGENT.into())],
                cover_url: item.thumbnail.clone(),
            },
            duration_ms: item.duration_ms,
            fetched_at: Instant::now(),
            item,
        };
        Some(resolved)
    };
    if !force_refresh && let Some(resolved) = try_direct() {
        return Ok(resolved);
    }
    let helper = match find_yt_dlp(deadline, &cancelled) {
        Ok(helper) => helper.with_runtime(deadline, &cancelled),
        Err(HelperError::Missing | HelperError::Incompatible) if force_refresh => {
            return try_direct()
                .ok_or_else(|| "Не удалось обновить ссылку на аудио YouTube".into());
        }
        Err(error) => return Err(error.message().into()),
    };

    let url = format!("https://music.youtube.com/watch?v={}", item.id);
    let args = [
        "--skip-download",
        "--extractor-args",
        // Preserve the helper's compatible clients in the same process.
        "youtube:player_client=android_vr,ios,web,default",
        "-f",
        "bestaudio[ext=webm]/bestaudio[ext=m4a]/bestaudio",
        "--print",
        "%(.{url,ext,protocol,http_headers,duration,thumbnail,artist,uploader,title})j",
        url.as_str(),
    ];

    let out = run_yt_dlp_with_auth(&helper, &args, session, deadline, &cancelled)?;

    let Ok(v) = serde_json::from_slice::<Value>(&out.stdout) else {
        return Err("Некорректный JSON от yt-dlp".into());
    };

    let Some(stream_url) = v.get("url").and_then(|s| s.as_str()) else {
        return Err("YouTube не вернул прямую аудиоссылку".into());
    };

    if !url::Url::parse(stream_url)
        .is_ok_and(|url| url.scheme() == "https" && url.host_str().is_some())
        || v["protocol"]
            .as_str()
            .is_some_and(|protocol| protocol != "https")
    {
        return Err(HelperError::Format.message().into());
    }
    let ext = v
        .get("ext")
        .and_then(|s| s.as_str())
        .unwrap_or("m4a")
        .to_ascii_lowercase();

    let mut headers = Vec::new();
    if let Some(obj) = v.get("http_headers").and_then(|h| h.as_object()) {
        for (k, val) in obj {
            if let Some(vs) = val.as_str() {
                headers.push((k.clone(), vs.to_string()));
            }
        }
    }

    let duration_ms = v
        .get("duration")
        .and_then(|d| d.as_f64())
        .map(|s| (s * 1000.0) as u64)
        .or(item.duration_ms);

    let cover_url = item.thumbnail.clone().or_else(|| {
        v.get("thumbnail")
            .and_then(|s| s.as_str())
            .map(|s| s.to_string())
    });

    let mut updated = item.clone();
    if updated.artist == "YouTube" || updated.artist == "YouTube Music" {
        if let Some(a) = v
            .get("artist")
            .and_then(Value::as_str)
            .or_else(|| v["uploader"].as_str())
        {
            updated.artist = a.replace(" - Topic", "");
        }
    }
    if updated.title.starts_with("YouTube · ")
        && let Some(title) = v["title"].as_str()
    {
        updated.title = title.into();
    }
    updated.duration_ms = duration_ms;
    updated.thumbnail = cover_url.clone();

    Ok(ResolvedSource {
        item: updated,
        source: TrackSource::HttpVod {
            url: stream_url.to_string(),
            ext,
            headers,
            cover_url,
        },
        duration_ms,
        fetched_at: Instant::now(),
    })
}

fn yt_download(
    item: &YtTrackItem,
    dest_dir: &Path,
    session: &Session,
    cancelled: &impl Fn() -> bool,
) -> Result<DownloadedFile, String> {
    if !valid_video_id(&item.id) {
        return Err("Некорректный ID YouTube".into());
    }
    if cancelled() {
        return Err(HelperError::Cancelled.message().into());
    }
    let dest_dir = prepare_destination(dest_dir).map_err(|_| HelperError::Destination.message())?;
    let probe_deadline = Instant::now() + Duration::from_secs(8);
    let helper = find_yt_dlp(probe_deadline, cancelled)
        .map_err(HelperError::message)?
        .with_runtime(probe_deadline, cancelled);
    download_with_helper(
        &helper,
        item,
        &dest_dir,
        session,
        Instant::now() + Duration::from_secs(300),
        cancelled,
    )
}

fn prepare_destination(dest_dir: &Path) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dest_dir)?;
    let dir = crate::core::ytm::secrets::PrivateDir::in_directory(dest_dir)?;
    crate::core::ytm::secrets::write_private(&dir.path(), b"")?;
    dir.close()?;
    dest_dir.canonicalize()
}

fn download_with_helper(
    helper: &Helper,
    item: &YtTrackItem,
    dest_dir: &Path,
    session: &Session,
    deadline: Instant,
    cancelled: &impl Fn() -> bool,
) -> Result<DownloadedFile, String> {
    let destination_error = || HelperError::Destination.message();
    let existing = dest_dir
        .read_dir()
        .and_then(|entries| {
            entries
                .map(|entry| entry.map(|entry| entry.file_name()))
                .collect::<std::io::Result<HashSet<_>>>()
        })
        .map_err(|_| destination_error())?;
    let path = dest_dir.to_str().ok_or_else(destination_error)?;
    let output_path = format!("home:{path}");
    let url = format!("https://music.youtube.com/watch?v={}", item.id);
    let args = [
        "--no-overwrites",
        "--no-simulate",
        "--print",
        "after_move:%(filepath)j",
        "-f",
        "bestaudio[ext=m4a]/bestaudio[ext=webm]/bestaudio",
        "-P",
        &output_path,
        "-o",
        "%(uploader)s - %(title)s.%(ext)s",
        &url,
    ];

    let output = run_yt_dlp_with_auth(helper, &args, session, deadline, cancelled)?;
    let path: PathBuf = serde_json::from_slice(&output.stdout).map_err(|_| destination_error())?;
    let path = path.canonicalize().map_err(|_| destination_error())?;
    if path.parent() != Some(dest_dir) || !path.is_file() {
        return Err(destination_error().into());
    }
    let already_present = path.file_name().is_some_and(|name| existing.contains(name));
    Ok(DownloadedFile {
        path,
        already_present,
    })
}

fn install_yt_dlp_helper() -> StreamResult {
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(90)))
        .user_agent("term-player/0.1")
        .build()
        .new_agent();

    let mut resp = match agent.get(YT_DLP_RELEASE_URL).call() {
        Ok(r) => r,
        Err(e) => {
            return StreamResult::YtHelperFailed(format!(
                "Не удалось скачать {YT_DLP_BIN_NAME}: {e}"
            ));
        }
    };

    let mut bytes = Vec::with_capacity(16 * 1024 * 1024);
    if let Err(e) = resp.body_mut().as_reader().read_to_end(&mut bytes) {
        return StreamResult::YtHelperFailed(format!("Ошибка загрузки {YT_DLP_BIN_NAME}: {e}"));
    }

    let target = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join(YT_DLP_BIN_NAME)))
        .filter(|p| atomic_write(p, &bytes).is_ok())
        .or_else(|| {
            let managed = app_data_dir().join("bin").join(YT_DLP_BIN_NAME);
            atomic_write(&managed, &bytes).ok().map(|_| managed)
        });

    match target {
        Some(_path) => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&_path, std::fs::Permissions::from_mode(0o755));
            }
            let capabilities = helper_capabilities();
            if capabilities.helper {
                StreamResult::YtHelperInstalled(capabilities)
            } else {
                StreamResult::YtHelperFailed(HelperError::Incompatible.message().into())
            }
        }
        None => {
            StreamResult::YtHelperFailed(format!("Не удалось сохранить {YT_DLP_BIN_NAME} на диск"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::ytm::model::{YtmItem, track};

    fn source(url: &str) -> ResolvedSource {
        let YtmItem::Track { item, .. } = track(
            "SampleID001",
            "Title".into(),
            "Artist".into(),
            None,
            None,
            None,
        ) else {
            unreachable!()
        };
        ResolvedSource {
            item,
            source: TrackSource::HttpVod {
                url: url.into(),
                ext: "webm".into(),
                headers: Vec::new(),
                cover_url: None,
            },
            duration_ms: None,
            fetched_at: Instant::now(),
        }
    }

    #[test]
    fn cache_honors_signed_expiry_margin_and_default_ttl() {
        let now = UNIX_EPOCH + Duration::from_secs(1_000);
        let mut cache = ResolvedCache::default();
        let signed = source("https://example.com/audio?expire=1300");
        cache.insert(&signed, now);
        assert!(
            cache
                .get(&signed.item.id, now + Duration::from_secs(239))
                .is_some()
        );
        assert!(
            cache
                .get(&signed.item.id, now + Duration::from_secs(240))
                .is_none()
        );
        let unsigned = source("https://example.com/audio");
        cache.insert(&unsigned, now);
        assert!(
            cache
                .get(
                    &unsigned.item.id,
                    now + DEFAULT_URL_TTL - Duration::from_secs(1)
                )
                .is_some()
        );
        assert!(
            cache
                .get(&unsigned.item.id, now + DEFAULT_URL_TTL)
                .is_none()
        );
    }

    #[test]
    fn rejecting_an_old_source_keeps_a_newly_opened_one() {
        let mut cache = ResolvedCache::default();
        let now = SystemTime::now();
        let old = source("https://example.com/first");
        let fresh = source("https://example.com/fresh");
        let id = &old.item.id;
        cache.insert(&old, now);
        cache.invalidate(id, &old.source);
        assert!(cache.get(id, now).is_none());
        cache.insert(&fresh, now);
        cache.invalidate(id, &old.source);
        assert_eq!(cache.get(id, now).unwrap().source, fresh.source);
    }
}
