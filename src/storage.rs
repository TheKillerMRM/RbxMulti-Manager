use crate::models::{AccountStatus, PersistedState};
use std::fs;
use std::path::PathBuf;

pub fn data_root_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if dir.join("portable.flag").is_file() {
                let portable_dir = dir.join("data");
                let _ = fs::create_dir_all(&portable_dir);
                return portable_dir;
            }
        }
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        let dir = PathBuf::from(appdata).join("RbxMultiManager");
        let _ = fs::create_dir_all(&dir);
        return dir;
    }
    PathBuf::from(".")
}

pub fn state_file_path() -> PathBuf {
    let dir = data_root_dir();
    let _ = fs::create_dir_all(&dir);
    dir.join("state.json")
}

pub fn export_file_path() -> PathBuf {
    let dir = data_root_dir();
    let _ = fs::create_dir_all(&dir);
    dir.join("accounts_backup.json")
}

pub fn avatar_cache_path(user_id: u64) -> PathBuf {
    let dir = data_root_dir().join("avatars");
    let _ = fs::create_dir_all(&dir);
    dir.join(format!("{}.png", user_id))
}

fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

fn from_hex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    let bytes = s.as_bytes();
    for i in (0..bytes.len()).step_by(2) {
        let hi = (bytes[i] as char).to_digit(16)?;
        let lo = (bytes[i + 1] as char).to_digit(16)?;
        out.push(((hi << 4) | lo) as u8);
    }
    Some(out)
}

#[cfg(windows)]
pub fn protect_secret(plain: &str) -> String {
    if plain.is_empty() {
        return String::new();
    }
    use std::ptr;
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CryptProtectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };

    let data = plain.as_bytes();
    let in_blob = CRYPT_INTEGER_BLOB {
        cbData: data.len() as u32,
        pbData: data.as_ptr() as *mut u8,
    };
    let mut out_blob = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    };

    let ok = unsafe {
        CryptProtectData(
            &in_blob,
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
    };

    if ok != 0 && !out_blob.pbData.is_null() && out_blob.cbData > 0 {
        let slice = unsafe { std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize) };
        let encoded = format!("dpapi:{}", to_hex(slice));
        unsafe {
            LocalFree(out_blob.pbData as _);
        }
        encoded
    } else {
        format!("hex:{}", to_hex(data))
    }
}

#[cfg(not(windows))]
pub fn protect_secret(plain: &str) -> String {
    if plain.is_empty() {
        return String::new();
    }
    format!("hex:{}", to_hex(plain.as_bytes()))
}

#[cfg(windows)]
pub fn unprotect_secret(encoded: &str) -> String {
    if encoded.is_empty() {
        return String::new();
    }
    if let Some(hex_part) = encoded.strip_prefix("dpapi:") {
        if let Some(raw) = from_hex(hex_part) {
            use std::ptr;
            use windows_sys::Win32::Foundation::LocalFree;
            use windows_sys::Win32::Security::Cryptography::{
                CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
            };

            let in_blob = CRYPT_INTEGER_BLOB {
                cbData: raw.len() as u32,
                pbData: raw.as_ptr() as *mut u8,
            };
            let mut out_blob = CRYPT_INTEGER_BLOB {
                cbData: 0,
                pbData: ptr::null_mut(),
            };
            let ok = unsafe {
                CryptUnprotectData(
                    &in_blob,
                    ptr::null_mut(),
                    ptr::null(),
                    ptr::null_mut(),
                    ptr::null(),
                    CRYPTPROTECT_UI_FORBIDDEN,
                    &mut out_blob,
                )
            };
            if ok != 0 && !out_blob.pbData.is_null() && out_blob.cbData > 0 {
                let slice =
                    unsafe { std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize) };
                let s = String::from_utf8_lossy(slice).to_string();
                unsafe {
                    LocalFree(out_blob.pbData as _);
                }
                return s;
            }
        }
        return String::new();
    }
    if let Some(hex_part) = encoded.strip_prefix("hex:") {
        if let Some(raw) = from_hex(hex_part) {
            return String::from_utf8_lossy(&raw).to_string();
        }
    }
    String::new()
}

#[cfg(not(windows))]
pub fn unprotect_secret(encoded: &str) -> String {
    if let Some(hex_part) = encoded.strip_prefix("hex:") {
        if let Some(raw) = from_hex(hex_part) {
            return String::from_utf8_lossy(&raw).to_string();
        }
    }
    String::new()
}

pub fn load_state() -> PersistedState {
    let path = state_file_path();
    let Ok(text) = fs::read_to_string(&path) else {
        return PersistedState::default();
    };
    match serde_json::from_str::<PersistedState>(&text) {
        Ok(mut st) => {
            for acc in &mut st.accounts {
                acc.cookie_plain = unprotect_secret(&acc.cookie_enc);
                if acc.status == AccountStatus::Running || acc.status == AccountStatus::Checking {
                    acc.status = if acc.is_demo {
                        AccountStatus::Demo
                    } else if acc.cookie_plain.len() >= 20 {
                        AccountStatus::Valid
                    } else {
                        AccountStatus::Offline
                    };
                }
            }
            if st.app_settings.github_repo.trim().is_empty()
                || st
                    .app_settings
                    .github_repo
                    .eq_ignore_ascii_case("AxiomLabsPT/RbxMulti-Manager")
            {
                st.app_settings.github_repo = "TheKillerMRM/RbxMulti-Manager".to_string();
            }
            st
        }
        Err(_) => PersistedState::default(),
    }
}

pub fn save_state(state: &mut PersistedState) -> Result<(), String> {
    for acc in &mut state.accounts {
        if !acc.cookie_plain.is_empty() {
            acc.cookie_enc = protect_secret(&acc.cookie_plain);
        }
    }
    let mut snapshot = state.clone();
    for acc in &mut snapshot.accounts {
        if acc.status == AccountStatus::Running || acc.status == AccountStatus::Checking {
            acc.status = if acc.is_demo {
                AccountStatus::Demo
            } else if !acc.cookie_enc.is_empty() {
                AccountStatus::Valid
            } else {
                AccountStatus::Offline
            };
        }
    }
    let path = state_file_path();
    let tmp_path = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(&snapshot).map_err(|e| e.to_string())?;
    fs::write(&tmp_path, &json)
        .map_err(|e| format!("Falha ao salvar {}: {}", tmp_path.display(), e))?;
    if fs::rename(&tmp_path, &path).is_err() {
        fs::write(&path, &json)
            .map_err(|e| format!("Falha ao salvar {}: {}", path.display(), e))?;
        let _ = fs::remove_file(&tmp_path);
    }
    Ok(())
}

pub fn export_accounts_safe(state: &PersistedState) -> Result<String, String> {
    let mut sanitized = state.accounts.clone();
    for acc in &mut sanitized {
        acc.cookie_enc = String::new();
    }
    let path = export_file_path();
    let json = serde_json::to_string_pretty(&sanitized).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| e.to_string())?;
    Ok(path.display().to_string())
}
