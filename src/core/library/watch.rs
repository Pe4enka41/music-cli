//! Watches library roots and reports filesystem changes to the app.
//!
//! The app debounces the notifications and starts a normal incremental scan,
//! so new, changed and removed tracks show up without restarting the player.

use crossbeam_channel::Sender;
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::PathBuf;

/// Keeps the platform watcher alive. Drop it to stop watching.
pub struct LibraryWatcher {
    _watcher: RecommendedWatcher,
}

/// Starts watching every root. Missing roots are skipped; the next scan
/// recreates the watcher once the root exists.
pub fn watch_roots(
    roots: &[PathBuf],
    events: Sender<()>,
) -> notify::Result<LibraryWatcher> {
    let mut watcher = notify::recommended_watcher(move |result: notify::Result<notify::Event>| {
        let Ok(event) = result else {
            return;
        };
        if matches!(
            event.kind,
            EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
        ) {
            // A bounded channel coalesces bursts; one pending signal is enough.
            let _ = events.try_send(());
        }
    })?;

    for root in roots {
        let mode = if root.is_dir() {
            RecursiveMode::Recursive
        } else {
            RecursiveMode::NonRecursive
        };
        // A root can disappear between the scan and the watch call.
        let _ = watcher.watch(root, mode);
    }

    Ok(LibraryWatcher { _watcher: watcher })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn reports_created_files() {
        let dir = std::env::temp_dir().join(format!(
            "music-cli-watch-{:016x}",
            rand::random::<u64>()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let (tx, rx) = crossbeam_channel::bounded(1);
        let _watcher = watch_roots(std::slice::from_ref(&dir), tx).unwrap();
        std::fs::write(dir.join("new-track.mp3"), b"not really audio").unwrap();
        let notified = rx.recv_timeout(Duration::from_secs(5)).is_ok();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(notified, "the watcher did not report a created file");
    }
}
