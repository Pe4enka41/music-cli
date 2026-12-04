use crate::core::diagnostics::redact;
use crate::core::types::{PlaybackSnapshot, TrackMeta, TransportState};
use crossbeam_channel::{Receiver, Sender, bounded};
use regex::Regex;
use serde_json::{Value, json};
use std::io::{self, Read, Write};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const HANDSHAKE: u32 = 0;
const FRAME: u32 = 1;
const CLOSE: u32 = 2;
const PING: u32 = 3;
const PONG: u32 = 4;
const MAX_PAYLOAD: usize = 64 * 1024;
const POLL: Duration = Duration::from_millis(100);

#[derive(Clone, PartialEq, Eq)]
struct Activity {
    title: String,
    artist: String,
    album: String,
    start_ms: u64,
    duration_ms: Option<u64>,
}

impl Activity {
    fn matches(&self, track: &TrackMeta, start_ms: u64, duration_ms: Option<u64>) -> bool {
        self.title == track.title
            && self.artist == track.artist
            && self.album == track.album
            && self.duration_ms == duration_ms
            && self.start_ms.abs_diff(start_ms) < 1_500
    }

    fn payload(&self) -> Value {
        let details = safe_label(&self.title);
        let state = [safe_label(&self.artist), safe_label(&self.album)]
            .into_iter()
            .filter(|label| !label.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
        let mut activity = json!({
            "type": 2,
            "details": if details.is_empty() { "music-cli" } else { &details },
            "timestamps": { "start": self.start_ms / 1000 },
        });
        if !state.is_empty() {
            activity["state"] = json!(state.chars().take(128).collect::<String>());
        }
        if let Some(duration) = self.duration_ms {
            activity["timestamps"]["end"] = json!(self.start_ms.saturating_add(duration) / 1000);
        }
        activity
    }
}

fn safe_label(label: &str) -> String {
    static PRIVATE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?i)[a-z][a-z0-9+.-]*://[^\s"'<>]+|\b(?:bearer|basic)\s+[^\s"',;<>]+"#)
            .unwrap()
    });
    let clean = redact(label);
    PRIVATE
        .replace_all(&clean, "[redacted]")
        .trim()
        .chars()
        .filter(|ch| !ch.is_control())
        .take(128)
        .collect()
}

#[derive(Clone, Default)]
struct State {
    client_id: Option<String>,
    activity: Option<Activity>,
}

struct Worker {
    wake: Sender<()>,
    done: Receiver<()>,
}

#[derive(Default)]
pub struct DiscordPresence {
    state: Arc<Mutex<State>>,
    worker: Option<Worker>,
}

pub fn valid_client_id(id: &str) -> bool {
    matches!(id.parse::<u64>(), Ok(value) if value > 0)
        && id.bytes().all(|byte| byte.is_ascii_digit())
}

impl DiscordPresence {
    pub fn configure(&mut self, enabled: bool, id: &str) {
        if enabled && valid_client_id(id) {
            if self.worker.is_none() {
                let (wake, wake_rx) = bounded(1);
                let (done_tx, done) = bounded(1);
                let state = self.state.clone();
                if std::thread::Builder::new()
                    .name("discord-rpc".into())
                    .spawn(move || {
                        run_worker(&state, &wake_rx);
                        let _ = done_tx.send(());
                    })
                    .is_ok()
                {
                    self.worker = Some(Worker { wake, done });
                }
            }
            self.state.lock().unwrap().client_id = Some(id.into());
        } else {
            *self.state.lock().unwrap() = State::default();
        }
        self.wake();
    }

    pub fn update(&self, snapshot: &PlaybackSnapshot, track: Option<&TrackMeta>) {
        if self.worker.is_none() {
            return;
        }
        let mut state = self.state.lock().unwrap();
        if state.client_id.is_none() {
            return;
        }
        if let Some(track) = track.filter(|_| snapshot.state == TransportState::Playing) {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default();
            let start_ms = (now.as_millis() as u64).saturating_sub(snapshot.position_ms);
            let duration_ms = snapshot.duration_ms.or(track.duration_ms);
            if state
                .activity
                .as_ref()
                .is_some_and(|activity| activity.matches(track, start_ms, duration_ms))
            {
                return;
            }
            state.activity = Some(Activity {
                title: track.title.clone(),
                artist: track.artist.clone(),
                album: track.album.clone(),
                start_ms,
                duration_ms,
            });
        } else if state.activity.take().is_none() {
            return;
        }
        drop(state);
        self.wake();
    }

    fn wake(&self) {
        if let Some(worker) = &self.worker {
            let _ = worker.wake.try_send(());
        }
    }

    pub fn shutdown(&mut self) {
        if let Some(Worker { wake, done }) = self.worker.take() {
            drop(wake);
            let _ = done.recv_timeout(Duration::from_millis(250));
        }
    }
}

fn run_worker(state: &Mutex<State>, wake: &Receiver<()>) {
    let mut client_id = None;
    let mut connection = None;
    let mut backoff = Duration::from_secs(1);
    let mut retry_at = Instant::now();

    loop {
        let desired = state.lock().unwrap().clone();
        if desired.client_id != client_id {
            clear_connection(connection.take());
            client_id = desired.client_id;
            backoff = Duration::from_secs(1);
            retry_at = Instant::now();
        }

        if let Some(id) = &client_id {
            if connection.is_some() || Instant::now() >= retry_at {
                let result = match connection.as_mut() {
                    Some(session) => session.update(desired.activity.as_ref()),
                    None => Session::connect(id).map(|session| connection = Some(session)),
                };
                if result.is_err() {
                    if connection.as_ref().is_some_and(|session| session.ready) {
                        backoff = Duration::from_secs(1);
                    }
                    connection = None;
                    retry_at = Instant::now() + backoff;
                    backoff = (backoff * 2).min(Duration::from_secs(30));
                }
            }
            let wait = if connection.is_some() {
                POLL
            } else {
                retry_at.saturating_duration_since(Instant::now())
            };
            if matches!(
                wake.recv_timeout(wait),
                Err(crossbeam_channel::RecvTimeoutError::Disconnected)
            ) {
                break;
            }
        } else if wake.recv().is_err() {
            break;
        }
    }
    clear_connection(connection);
}

fn clear_connection(connection: Option<Session>) {
    if let Some(mut session) = connection
        && session.ready
        && session.published.is_some()
    {
        let _ = session.publish(None);
    }
}

struct Session {
    pipe: Pipe,
    connected_at: Instant,
    ready: bool,
    input: Vec<u8>,
    published: Option<Activity>,
    nonce: u64,
}

impl Session {
    fn connect(id: &str) -> io::Result<Self> {
        Self::open(connect_pipe()?, id)
    }

    fn open(mut pipe: Pipe, id: &str) -> io::Result<Self> {
        send_json(&mut pipe, HANDSHAKE, &json!({ "v": 1, "client_id": id }))?;
        Ok(Self {
            pipe,
            connected_at: Instant::now(),
            ready: false,
            input: Vec::new(),
            published: None,
            nonce: 0,
        })
    }

    fn update(&mut self, activity: Option<&Activity>) -> io::Result<()> {
        let mut incoming = [0; 4096];
        match read_pipe(&mut self.pipe, &mut incoming) {
            Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
            Ok(size) => self.input.extend_from_slice(&incoming[..size]),
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) => {}
            Err(error) => return Err(error),
        }
        while let Some((opcode, payload)) = decode_frame(&mut self.input)? {
            match opcode {
                FRAME if !self.ready => {
                    let data: Value = serde_json::from_slice(&payload)?;
                    self.ready = data["cmd"] == "DISPATCH" && data["evt"] == "READY";
                }
                PING => self.pipe.write_all(&encode_frame(PONG, &payload)?)?,
                CLOSE => return Err(io::ErrorKind::ConnectionAborted.into()),
                _ => {}
            }
        }
        if !self.ready && self.connected_at.elapsed() >= Duration::from_secs(2) {
            return Err(io::ErrorKind::TimedOut.into());
        }
        if self.ready && self.published.as_ref() != activity {
            self.publish(activity)?;
            self.published = activity.cloned();
        }
        Ok(())
    }

    fn publish(&mut self, activity: Option<&Activity>) -> io::Result<()> {
        self.nonce += 1;
        send_json(
            &mut self.pipe,
            FRAME,
            &activity_message(self.nonce, activity),
        )
    }
}

fn activity_message(nonce: u64, activity: Option<&Activity>) -> Value {
    json!({
        "cmd": "SET_ACTIVITY",
        "nonce": nonce.to_string(),
        "args": { "pid": std::process::id(), "activity": activity.map(Activity::payload) },
    })
}

fn send_json(pipe: &mut impl Write, opcode: u32, payload: &Value) -> io::Result<()> {
    pipe.write_all(&encode_frame(opcode, &serde_json::to_vec(payload)?)?)
}

fn encode_frame(opcode: u32, payload: &[u8]) -> io::Result<Vec<u8>> {
    if payload.len() > MAX_PAYLOAD {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut frame = Vec::with_capacity(8 + payload.len());
    frame.extend_from_slice(&opcode.to_le_bytes());
    frame.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    frame.extend_from_slice(payload);
    Ok(frame)
}

fn decode_frame(input: &mut Vec<u8>) -> io::Result<Option<(u32, Vec<u8>)>> {
    if input.len() < 8 {
        return Ok(None);
    }
    let opcode = u32::from_le_bytes(input[..4].try_into().unwrap());
    let size = u32::from_le_bytes(input[4..8].try_into().unwrap()) as usize;
    if size > MAX_PAYLOAD {
        return Err(io::ErrorKind::InvalidData.into());
    }
    if input.len() < 8 + size {
        return Ok(None);
    }
    let payload = input[8..8 + size].to_vec();
    input.drain(..8 + size);
    Ok(Some((opcode, payload)))
}

#[cfg(windows)]
type Pipe = std::fs::File;

#[cfg(windows)]
fn read_pipe(pipe: &mut Pipe, buffer: &mut [u8]) -> io::Result<usize> {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;
    use std::ptr::null_mut;
    use windows_sys::Win32::Foundation::HANDLE;
    use windows_sys::core::BOOL;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn PeekNamedPipe(
            handle: HANDLE,
            buffer: *mut c_void,
            size: u32,
            read: *mut u32,
            available: *mut u32,
            left: *mut u32,
        ) -> BOOL;
    }

    // Rust's File can return zero when a nonblocking pipe is temporarily empty.
    // Probe first so an idle session and a disconnected peer are distinguishable.
    let mut available = 0;
    let result = unsafe {
        PeekNamedPipe(
            pipe.as_raw_handle(),
            null_mut(),
            0,
            null_mut(),
            &mut available,
            null_mut(),
        )
    };
    if result == 0 {
        return Err(io::Error::last_os_error());
    }
    if available == 0 {
        return Err(io::ErrorKind::WouldBlock.into());
    }
    let size = buffer.len().min(available as usize);
    pipe.read(&mut buffer[..size])
}

#[cfg(windows)]
fn connect_pipe() -> io::Result<Pipe> {
    (0..10)
        .find_map(|index| open_named_pipe(&format!(r"\\.\pipe\discord-ipc-{index}")).ok())
        .ok_or_else(|| io::ErrorKind::NotFound.into())
}

#[cfg(windows)]
fn open_named_pipe(name: &str) -> io::Result<Pipe> {
    use std::fs::OpenOptions;
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Foundation::HANDLE;
    use windows_sys::core::BOOL;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetNamedPipeHandleState(
            handle: HANDLE,
            mode: *const u32,
            count: *const u32,
            timeout: *const u32,
        ) -> BOOL;
    }
    // PIPE_NOWAIT with byte reads keeps both reads and writes bounded.
    const PIPE_NOWAIT: u32 = 1;
    let pipe = OpenOptions::new().read(true).write(true).open(name)?;
    let configured = unsafe {
        SetNamedPipeHandleState(
            pipe.as_raw_handle(),
            &PIPE_NOWAIT,
            std::ptr::null(),
            std::ptr::null(),
        )
    };
    if configured == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(pipe)
}

#[cfg(unix)]
type Pipe = std::os::unix::net::UnixStream;

#[cfg(unix)]
fn read_pipe(pipe: &mut Pipe, buffer: &mut [u8]) -> io::Result<usize> {
    pipe.read(buffer)
}

#[cfg(unix)]
fn connect_pipe() -> io::Result<Pipe> {
    for path in unix_socket_paths(|key| std::env::var_os(key)) {
        if let Ok(pipe) = Pipe::connect(path) {
            pipe.set_nonblocking(true)?;
            return Ok(pipe);
        }
    }
    Err(io::ErrorKind::NotFound.into())
}

#[cfg(any(unix, test))]
fn unix_socket_paths(
    env: impl FnMut(&str) -> Option<std::ffi::OsString>,
) -> impl Iterator<Item = std::path::PathBuf> {
    use std::path::PathBuf;

    ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"]
        .into_iter()
        .filter_map(env)
        .map(PathBuf::from)
        .filter(|dir| dir.is_absolute())
        .chain([PathBuf::from("/tmp")])
        .flat_map(|dir| (0..10).map(move |index| dir.join(format!("discord-ipc-{index}"))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unix_discord_sockets_use_absolute_runtime_and_tmp_dirs() {
        use std::path::Path;

        let base = std::env::current_dir().unwrap();
        let runtime = base.join("runtime");
        let tmp = base.join("var/folders/discord/T");
        let paths: Vec<_> = unix_socket_paths(|key| match key {
            "XDG_RUNTIME_DIR" => Some(runtime.clone().into_os_string()),
            "TMPDIR" => Some(tmp.clone().into_os_string()),
            "TMP" => Some("relative".into()),
            "TEMP" => Some("".into()),
            _ => None,
        })
        .collect();
        assert_eq!(paths.len(), 30);
        assert_eq!(paths[0], runtime.join("discord-ipc-0"));
        assert_eq!(paths[10], tmp.join("discord-ipc-0"));
        assert_eq!(paths[19], tmp.join("discord-ipc-9"));
        assert_eq!(paths[29], Path::new("/tmp").join("discord-ipc-9"));
    }

    #[test]
    fn frames_survive_partial_and_combined_reads_and_reject_oversized_lengths() {
        let frame = encode_frame(HANDSHAKE, b"hello").unwrap();
        assert_eq!(&frame[..8], &[0, 0, 0, 0, 5, 0, 0, 0]);
        let mut input = frame[..10].to_vec();
        assert_eq!(decode_frame(&mut input).unwrap(), None);
        input.extend_from_slice(&frame[10..]);
        input.extend(encode_frame(PING, b"").unwrap());
        assert_eq!(
            decode_frame(&mut input).unwrap(),
            Some((HANDSHAKE, b"hello".to_vec()))
        );
        assert_eq!(decode_frame(&mut input).unwrap(), Some((PING, vec![])));
        assert!(input.is_empty());
        input.extend([0, 0, 0, 0, 1, 0, 1, 0]);
        assert!(decode_frame(&mut input).is_err());
    }

    #[test]
    fn activity_only_contains_safe_metadata_and_playback_timestamps() {
        let activity = Activity {
            title: "Song https://example.test/opaque-stream-path".into(),
            artist: "Artist".into(),
            album: "Album token=private-value".into(),
            start_ms: 1_700_000_000_250,
            duration_ms: Some(84_000),
        };
        let message = activity_message(7, Some(&activity));
        assert_eq!(message["cmd"], "SET_ACTIVITY");
        assert_eq!(message["nonce"], "7");
        let payload = &message["args"]["activity"];
        assert_eq!(payload["details"], "Song [redacted]");
        assert_eq!(payload["state"], "Artist · Album token=[redacted]");
        assert_eq!(payload["timestamps"]["start"], 1_700_000_000_u64);
        assert_eq!(payload["timestamps"]["end"], 1_700_000_084_u64);
        assert!(!message.to_string().contains("opaque-stream-path"));
        assert!(activity_message(8, None)["args"]["activity"].is_null());
    }

    #[cfg(windows)]
    #[test]
    fn windows_pipe_handshakes_publishes_and_clears_on_disconnect() {
        use std::ffi::c_void;
        use std::os::windows::io::{AsRawHandle, FromRawHandle};
        use std::ptr::null_mut;
        use windows_sys::Win32::Foundation::{ERROR_PIPE_CONNECTED, HANDLE, INVALID_HANDLE_VALUE};
        use windows_sys::core::BOOL;

        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn CreateNamedPipeW(
                name: *const u16,
                open_mode: u32,
                pipe_mode: u32,
                max_instances: u32,
                out_size: u32,
                in_size: u32,
                timeout: u32,
                security: *mut c_void,
            ) -> HANDLE;
            fn ConnectNamedPipe(pipe: HANDLE, overlapped: *mut c_void) -> BOOL;
        }

        fn receive(pipe: &mut Pipe, expected_opcode: u32) -> Value {
            let mut header = [0; 8];
            pipe.read_exact(&mut header).unwrap();
            let size = u32::from_le_bytes(header[4..].try_into().unwrap()) as usize;
            assert!(size <= MAX_PAYLOAD);
            assert_eq!(
                u32::from_le_bytes(header[..4].try_into().unwrap()),
                expected_opcode
            );
            let mut payload = vec![0; size];
            pipe.read_exact(&mut payload).unwrap();
            serde_json::from_slice(&payload).unwrap()
        }

        let name = format!(
            r"\\.\pipe\music-cli-test-{}-{:x}",
            std::process::id(),
            rand::random::<u64>()
        );
        let wide: Vec<_> = name.encode_utf16().chain([0]).collect();
        let handle = unsafe { CreateNamedPipeW(wide.as_ptr(), 3, 0, 1, 4096, 4096, 0, null_mut()) };
        assert_ne!(
            handle,
            INVALID_HANDLE_VALUE,
            "{}",
            io::Error::last_os_error()
        );
        let mut server = unsafe { Pipe::from_raw_handle(handle) };
        let peer = std::thread::spawn(move || {
            if unsafe { ConnectNamedPipe(server.as_raw_handle(), null_mut()) } == 0 {
                assert_eq!(
                    io::Error::last_os_error().raw_os_error(),
                    Some(ERROR_PIPE_CONNECTED as i32)
                );
            }
            assert_eq!(
                receive(&mut server, HANDSHAKE),
                json!({"v": 1, "client_id": "123"})
            );
            send_json(
                &mut server,
                FRAME,
                &json!({"cmd": "DISPATCH", "evt": "READY"}),
            )
            .unwrap();
            assert_eq!(
                receive(&mut server, FRAME)["args"]["activity"]["details"],
                "Test song"
            );
            assert!(receive(&mut server, FRAME)["args"]["activity"].is_null());
        });

        let mut session = Session::open(open_named_pipe(&name).unwrap(), "123").unwrap();
        let activity = Activity {
            title: "Test song".into(),
            artist: "Test artist".into(),
            album: String::new(),
            start_ms: 100_000,
            duration_ms: None,
        };
        while !session.ready {
            session.update(Some(&activity)).unwrap();
            std::thread::sleep(Duration::from_millis(5));
        }
        clear_connection(Some(session));
        peer.join().unwrap();
    }
}
