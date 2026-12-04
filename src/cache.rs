use crate::config::{app_data_dir, library_cache_path, lyrics_cache_dir};
use crate::core::library::is_link;
use std::fs;
use std::io;
use std::path::Path;

fn metadata(path: &Path) -> io::Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if !is_link(&metadata) => Ok(Some(metadata)),
        Ok(_) => Ok(None),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn size(path: &Path) -> io::Result<u64> {
    let mut total = 0u64;
    let mut pending = vec![path.to_path_buf()];
    while let Some(path) = pending.pop() {
        let Some(metadata) = metadata(&path)? else {
            continue;
        };
        if metadata.is_file() {
            total = total.saturating_add(metadata.len());
        } else if metadata.is_dir() {
            for entry in fs::read_dir(path)? {
                pending.push(entry?.path());
            }
        }
    }
    Ok(total)
}

pub fn print_info() -> io::Result<()> {
    let data = app_data_dir();
    let directory = metadata(&data)?.is_some_and(|metadata| metadata.is_dir());
    for (name, path) in [
        ("Data (total)", data.clone()),
        ("Config", data.join("config.json")),
        ("Library cache", library_cache_path()),
        ("Lyrics cache", lyrics_cache_dir()),
        ("Downloads", data.join("downloads")),
    ] {
        println!(
            "{name}: {} ({} bytes)",
            path.display(),
            if directory { size(&path)? } else { 0 }
        );
    }
    Ok(())
}

fn remove_cached_file(path: &Path) -> io::Result<bool> {
    if metadata(path)?.is_some_and(|metadata| metadata.is_file()) {
        match fs::remove_file(path) {
            Ok(()) => return Ok(true),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    Ok(false)
}

pub fn clear() -> io::Result<()> {
    let count = clear_at(&app_data_dir(), &library_cache_path(), &lyrics_cache_dir())?;
    println!("Removed {count} cache files.");
    Ok(())
}

fn clear_at(root: &Path, library: &Path, lyrics: &Path) -> io::Result<usize> {
    if !metadata(root)?.is_some_and(|metadata| metadata.is_dir()) {
        return Ok(0);
    }
    let mut count = usize::from(remove_cached_file(library)?);
    if metadata(lyrics)?.is_some_and(|metadata| metadata.is_dir()) {
        for entry in fs::read_dir(lyrics)? {
            let entry = entry?;
            let name = entry.file_name();
            if name
                .to_str()
                .and_then(|name| name.strip_suffix(".json"))
                .is_some_and(|id| id.len() == 16 && id.bytes().all(|byte| byte.is_ascii_hexdigit()))
            {
                count += usize::from(remove_cached_file(&entry.path())?);
            }
        }
    }
    Ok(count)
}
