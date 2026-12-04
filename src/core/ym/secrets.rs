use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize)]
pub struct StoredYmSession {
    pub token: String,
    #[serde(default)]
    pub uid: Option<u64>,
    #[serde(default)]
    pub login: Option<String>,
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub has_plus: bool,
}

impl std::fmt::Debug for StoredYmSession {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("StoredYmSession")
            .field("uid", &self.uid)
            .field("has_plus", &self.has_plus)
            .finish_non_exhaustive()
    }
}

pub struct YmSecretStore(PathBuf);

impl YmSecretStore {
    pub fn new(directory: &Path) -> Self {
        Self(directory.join("ym-session"))
    }

    pub fn load(&self) -> io::Result<Option<StoredYmSession>> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            match fs::symlink_metadata(&self.0) {
                Ok(metadata)
                    if !metadata.is_file() || metadata.permissions().mode() & 0o077 != 0 =>
                {
                    return Err(io::Error::other(
                        "Небезопасные права файла сессии Яндекс Музыки",
                    ));
                }
                Ok(_) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
                Err(error) => return Err(error),
            }
        }
        let bytes = match fs::read(&self.0) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        #[cfg(windows)]
        let bytes = dpapi(&bytes, false)?;
        serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|_| io::Error::other("Повреждён файл сессии Яндекс Музыки"))
    }

    pub fn save(&self, session: &StoredYmSession) -> io::Result<()> {
        let bytes = serde_json::to_vec(session)
            .map_err(|_| io::Error::other("Сохранение сессии Яндекс Музыки"))?;
        #[cfg(windows)]
        return crate::config::atomic_write(&self.0, &dpapi(&bytes, true)?);
        #[cfg(not(windows))]
        crate::config::atomic_write(&self.0, &bytes)
    }

    pub fn clear(&self) -> io::Result<()> {
        match fs::remove_file(&self.0) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            result => result,
        }
    }
}

#[cfg(windows)]
fn dpapi(input: &[u8], protect: bool) -> io::Result<Vec<u8>> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    };

    let input = CRYPT_INTEGER_BLOB {
        cbData: input.len().try_into().map_err(io::Error::other)?,
        pbData: input.as_ptr().cast_mut(),
    };
    let mut output = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: null_mut(),
    };
    let ok = unsafe {
        if protect {
            CryptProtectData(
                &input,
                null(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        } else {
            CryptUnprotectData(
                &input,
                null_mut(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        }
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    let slice = unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize) };
    let data = slice.to_vec();
    unsafe {
        LocalFree(output.pbData.cast());
    }
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ym_secret_store_round_trips_and_clears() {
        let dir =
            std::env::temp_dir().join(format!("music-cli-ym-test-{:016x}", rand::random::<u64>()));
        fs::create_dir_all(&dir).unwrap();
        let store = YmSecretStore::new(&dir);
        assert!(store.load().unwrap().is_none());

        let session = StoredYmSession {
            token: "y0_test_secret_token".to_string(),
            uid: Some(42),
            login: Some("tester".to_string()),
            display_name: Some("Tester".to_string()),
            has_plus: true,
        };
        store.save(&session).unwrap();
        let loaded = store.load().unwrap().unwrap();
        assert_eq!(loaded.token, "y0_test_secret_token");
        assert_eq!(loaded.uid, Some(42));
        assert!(loaded.has_plus);

        let dbg = format!("{loaded:?}");
        assert!(!dbg.contains("y0_test_secret_token"));

        store.clear().unwrap();
        assert!(store.load().unwrap().is_none());
        let _ = fs::remove_dir_all(&dir);
    }
}
