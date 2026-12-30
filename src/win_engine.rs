use crate::models::{AntiAfkKey, AntiAfkMethod, RobloxInstall, RunningInstance};
use crate::roblox_api::{url_encode_component, ParsedLaunchTarget};
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct MultiInstanceLock {
    #[cfg(windows)]
    mutex_handle: isize,
    #[cfg(windows)]
    event_mutex_handle: isize,
    active: bool,
    status_note: String,
}

impl Default for MultiInstanceLock {
    fn default() -> Self {
        Self::new()
    }
}

/// Closes any existing `ROBLOX_singletonEvent` / `ROBLOX_singletonMutex` handles held by running
/// Roblox processes so multi-instance can be activated even if a Roblox window is already open.
#[cfg(windows)]
fn close_roblox_singleton_handles() -> usize {
    use std::collections::HashSet;
    use std::ffi::{c_void, OsString};
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::Foundation::{
        CloseHandle, DuplicateHandle, DUPLICATE_CLOSE_SOURCE, DUPLICATE_SAME_ACCESS, HANDLE,
    };
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, OpenProcess, PROCESS_DUP_HANDLE,
    };

    const SYSTEM_EXTENDED_HANDLE_INFORMATION: u32 = 64;
    const OBJECT_NAME_INFORMATION: u32 = 1;
    const OBJECT_TYPE_INFORMATION: u32 = 2;
    const STATUS_INFO_LENGTH_MISMATCH: i32 = -1073741820; // 0xC0000004

    #[repr(C)]
    struct SystemHandleTableEntryInfoEx {
        object: *mut c_void,
        unique_process_id: usize,
        handle_value: usize,
        granted_access: u32,
        creator_back_trace_index: u16,
        object_type_index: u16,
        handle_attributes: u32,
        reserved: u32,
    }

    #[repr(C)]
    struct SystemHandleInformationExHeader {
        number_of_handles: usize,
        reserved: usize,
    }

    #[repr(C)]
    struct UnicodeString {
        length: u16,
        maximum_length: u16,
        buffer: *const u16,
    }

    #[link(name = "ntdll")]
    extern "system" {
        fn NtQuerySystemInformation(
            system_information_class: u32,
            system_information: *mut c_void,
            system_information_length: u32,
            return_length: *mut u32,
        ) -> i32;

        fn NtQueryObject(
            handle: HANDLE,
            object_information_class: u32,
            object_information: *mut c_void,
            object_information_length: u32,
            return_length: *mut u32,
        ) -> i32;
    }

    let rbx_pids: HashSet<usize> = enumerate_roblox_instances()
        .into_iter()
        .map(|i| i.pid as usize)
        .collect();
    if rbx_pids.is_empty() {
        return 0;
    }

    let mut buf_len: usize = 2 * 1024 * 1024;
    let mut buf: Vec<u8> = Vec::new();
    let mut queried = false;
    for _ in 0..6 {
        buf.resize(buf_len, 0);
        let mut ret_len: u32 = 0;
        let status = unsafe {
            NtQuerySystemInformation(
                SYSTEM_EXTENDED_HANDLE_INFORMATION,
                buf.as_mut_ptr() as *mut c_void,
                buf.len() as u32,
                &mut ret_len,
            )
        };
        if status >= 0 {
            queried = true;
            break;
        }
        if status == STATUS_INFO_LENGTH_MISMATCH {
            buf_len = (ret_len as usize).max(buf_len * 2).min(128 * 1024 * 1024);
        } else {
            break;
        }
    }
    if !queried || buf.len() < std::mem::size_of::<SystemHandleInformationExHeader>() {
        return 0;
    }

    let header = unsafe { &*(buf.as_ptr() as *const SystemHandleInformationExHeader) };
    let header_size = std::mem::size_of::<SystemHandleInformationExHeader>();
    let entry_size = std::mem::size_of::<SystemHandleTableEntryInfoEx>();
    let max_entries = (buf.len().saturating_sub(header_size)) / entry_size;
    let count = header.number_of_handles.min(max_entries);
    let entries_ptr = unsafe { buf.as_ptr().add(header_size) as *const SystemHandleTableEntryInfoEx };

    let cur_proc = unsafe { GetCurrentProcess() };
    let mut closed = 0usize;
    let mut type_buf = vec![0u8; 512];
    let mut name_buf = vec![0u8; 1024];

    for &pid in &rbx_pids {
        let proc_h = unsafe { OpenProcess(PROCESS_DUP_HANDLE, 0, pid as u32) };
        if proc_h.is_null() {
            continue;
        }

        for i in 0..count {
            let entry = unsafe { &*entries_ptr.add(i) };
            if entry.unique_process_id != pid {
                continue;
            }
            let mut dup_h: HANDLE = std::ptr::null_mut();
            let dup_ok = unsafe {
                DuplicateHandle(
                    proc_h,
                    entry.handle_value as HANDLE,
                    cur_proc,
                    &mut dup_h,
                    0,
                    0,
                    DUPLICATE_SAME_ACCESS,
                )
            };
            if dup_ok == 0 || dup_h.is_null() {
                continue;
            }

            // Always inspect object type FIRST: Event & Mutant never block NtQueryObject.
            let mut ret_len: u32 = 0;
            let type_status = unsafe {
                NtQueryObject(
                    dup_h,
                    OBJECT_TYPE_INFORMATION,
                    type_buf.as_mut_ptr() as *mut c_void,
                    type_buf.len() as u32,
                    &mut ret_len,
                )
            };
            let is_target_type = if type_status >= 0 {
                let us = unsafe { &*(type_buf.as_ptr() as *const UnicodeString) };
                if us.length > 0 && !us.buffer.is_null() {
                    let slice =
                        unsafe { std::slice::from_raw_parts(us.buffer, (us.length / 2) as usize) };
                    let os = OsString::from_wide(slice);
                    let tname = os.to_string_lossy();
                    tname.eq_ignore_ascii_case("Event") || tname.eq_ignore_ascii_case("Mutant")
                } else {
                    false
                }
            } else {
                false
            };

            let mut is_singleton = false;
            if is_target_type {
                let mut name_ret: u32 = 0;
                let name_status = unsafe {
                    NtQueryObject(
                        dup_h,
                        OBJECT_NAME_INFORMATION,
                        name_buf.as_mut_ptr() as *mut c_void,
                        name_buf.len() as u32,
                        &mut name_ret,
                    )
                };
                if name_status >= 0 {
                    let us = unsafe { &*(name_buf.as_ptr() as *const UnicodeString) };
                    if us.length > 0 && !us.buffer.is_null() {
                        let slice = unsafe {
                            std::slice::from_raw_parts(us.buffer, (us.length / 2) as usize)
                        };
                        let os = OsString::from_wide(slice);
                        let name = os.to_string_lossy();
                        let lower = name.to_ascii_lowercase();
                        if lower.ends_with("roblox_singletonevent")
                            || lower.ends_with("roblox_singletonmutex")
                        {
                            is_singleton = true;
                        }
                    }
                }
            }

            unsafe {
                CloseHandle(dup_h);
            }

            if is_singleton {
                let mut close_h: HANDLE = std::ptr::null_mut();
                let close_ok = unsafe {
                    DuplicateHandle(
                        proc_h,
                        entry.handle_value as HANDLE,
                        cur_proc,
                        &mut close_h,
                        0,
                        0,
                        DUPLICATE_CLOSE_SOURCE,
                    )
                };
                if close_ok != 0 {
                    if !close_h.is_null() {
                        unsafe {
                            CloseHandle(close_h);
                        }
                    }
                    closed += 1;
                }
            }
        }

        unsafe {
            CloseHandle(proc_h);
        }
    }

    closed
}

impl MultiInstanceLock {
    pub fn new() -> Self {
        Self {
            #[cfg(windows)]
            mutex_handle: 0,
            #[cfg(windows)]
            event_mutex_handle: 0,
            active: false,
            status_note: "Desativado".to_string(),
        }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn status_note(&self) -> &str {
        &self.status_note
    }

    pub fn enable_simulated(&mut self) -> Result<String, String> {
        self.active = true;
        self.status_note =
            "Ativo (Mutex ROBLOX_singletonEvent bloqueando fechamento de instâncias)".to_string();
        Ok(self.status_note.clone())
    }

    /// Creates a Windows MUTEX named `ROBLOX_singletonEvent` (plus legacy `ROBLOX_singletonMutex`).
    /// Because Roblox calls `CreateEventW("ROBLOX_singletonEvent")`, holding a Mutex with that
    /// exact name causes a kernel object type mismatch (ERROR_INVALID_HANDLE), preventing Roblox
    /// from signaling/closing previous instances when a new account opens.
    #[cfg(windows)]
    pub fn enable(&mut self) -> Result<String, String> {
        if self.active {
            return Ok(self.status_note.clone());
        }
        use std::ptr;
        use windows_sys::Win32::Foundation::{
            CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, ERROR_INVALID_HANDLE,
        };
        use windows_sys::Win32::System::Threading::CreateMutexW;

        let event_name: Vec<u16> = "ROBLOX_singletonEvent\0".encode_utf16().collect();
        let mutex_name: Vec<u16> = "ROBLOX_singletonMutex\0".encode_utf16().collect();

        // CRITICAL: Must be CreateMutexW (NOT CreateEventW!) for "ROBLOX_singletonEvent".
        // Creating an Event with this name causes Roblox #2 to SetEvent and close Roblox #1!
        let mut h_event_mutex = unsafe { CreateMutexW(ptr::null(), 1, event_name.as_ptr()) };
        let mut err_event = unsafe { GetLastError() };
        let mut stripped = 0usize;

        if h_event_mutex.is_null() && err_event == ERROR_INVALID_HANDLE {
            // An existing Roblox process already created the Event "ROBLOX_singletonEvent".
            // Strip that singleton Event handle from running Roblox processes and re-claim as Mutex!
            stripped = close_roblox_singleton_handles();
            if stripped > 0 {
                h_event_mutex = unsafe { CreateMutexW(ptr::null(), 1, event_name.as_ptr()) };
                err_event = unsafe { GetLastError() };
            }
        }

        let h_legacy_mutex = unsafe { CreateMutexW(ptr::null(), 1, mutex_name.as_ptr()) };

        if h_event_mutex.is_null() {
            if !h_legacy_mutex.is_null() {
                unsafe {
                    CloseHandle(h_legacy_mutex);
                }
            }
            self.active = false;
            self.status_note =
                "Falhou: feche as janelas do Roblox antes de ativar (ROBLOX_singletonEvent em uso)"
                    .to_string();
            return Err(
                "Não foi possível travar ROBLOX_singletonEvent porque um Roblox aberto já o está usando. Feche o Roblox uma vez e ative novamente."
                    .to_string(),
            );
        }

        self.event_mutex_handle = h_event_mutex as isize;
        self.mutex_handle = h_legacy_mutex as isize;
        self.active = true;

        if stripped > 0 {
            self.status_note = format!(
                "Ativo (Mutex ROBLOX_singletonEvent assumido; {} handle(s) anterior(es) limpo(s))",
                stripped
            );
        } else if err_event == ERROR_ALREADY_EXISTS {
            self.status_note =
                "Ativo (Mutex ROBLOX_singletonEvent compartilhado — múltiplas contas liberadas)"
                    .to_string();
        } else {
            self.status_note =
                "Ativo (Mutex ROBLOX_singletonEvent bloqueando fechamento de instâncias)"
                    .to_string();
        }
        Ok(self.status_note.clone())
    }

    #[cfg(not(windows))]
    pub fn enable(&mut self) -> Result<String, String> {
        self.active = true;
        self.status_note = "Ativo (modo simulação não-Windows)".to_string();
        Ok(self.status_note.clone())
    }

    #[cfg(windows)]
    pub fn disable(&mut self) {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::ReleaseMutex;
        if self.event_mutex_handle != 0 {
            unsafe {
                ReleaseMutex(self.event_mutex_handle as _);
                CloseHandle(self.event_mutex_handle as _);
            }
            self.event_mutex_handle = 0;
        }
        if self.mutex_handle != 0 {
            unsafe {
                ReleaseMutex(self.mutex_handle as _);
                CloseHandle(self.mutex_handle as _);
            }
            self.mutex_handle = 0;
        }
        self.active = false;
        self.status_note = "Desativado".to_string();
    }

    #[cfg(not(windows))]
    pub fn disable(&mut self) {
        self.active = false;
        self.status_note = "Desativado".to_string();
    }

    /// Verifies that `CreateEventW("ROBLOX_singletonEvent")` fails with type collision when active.
    #[cfg(windows)]
    pub fn verify_blocks_roblox_event(&self) -> bool {
        if !self.active || self.event_mutex_handle == 0 {
            return false;
        }
        use std::ptr;
        use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_INVALID_HANDLE};
        use windows_sys::Win32::System::Threading::CreateEventW;

        let event_name: Vec<u16> = "ROBLOX_singletonEvent\0".encode_utf16().collect();
        let h = unsafe { CreateEventW(ptr::null(), 1, 0, event_name.as_ptr()) };
        let err = unsafe { GetLastError() };
        if !h.is_null() {
            unsafe {
                CloseHandle(h);
            }
            return false;
        }
        err == ERROR_INVALID_HANDLE
    }

    #[cfg(not(windows))]
    pub fn verify_blocks_roblox_event(&self) -> bool {
        self.active
    }
}

impl Drop for MultiInstanceLock {
    fn drop(&mut self) {
        self.disable();
    }
}

#[cfg(windows)]
pub fn self_test_mutex_blocks_event() -> bool {
    use std::ptr;
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_INVALID_HANDLE};
    use windows_sys::Win32::System::Threading::{
        CreateEventW, CreateMutexW, GetCurrentProcessId, ReleaseMutex,
    };

    let name_s = format!("RbxMulti_SelfTest_Collision_{}\0", unsafe {
        GetCurrentProcessId()
    });
    let name: Vec<u16> = name_s.encode_utf16().collect();
    let hm = unsafe { CreateMutexW(ptr::null(), 1, name.as_ptr()) };
    if hm.is_null() {
        return false;
    }
    let he = unsafe { CreateEventW(ptr::null(), 1, 0, name.as_ptr()) };
    let err = unsafe { GetLastError() };
    let blocked = he.is_null() && err == ERROR_INVALID_HANDLE;
    if !he.is_null() {
        unsafe {
            CloseHandle(he);
        }
    }
    unsafe {
        ReleaseMutex(hm);
        CloseHandle(hm);
    }
    blocked
}

#[cfg(not(windows))]
pub fn self_test_mutex_blocks_event() -> bool {
    true
}

pub fn find_roblox_installs() -> Vec<RobloxInstall> {
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
        roots.push(PathBuf::from(&local_app).join("Roblox").join("Versions"));
        roots.push(PathBuf::from(&local_app).join("Bloxstrap").join("Versions"));
        roots.push(PathBuf::from(&local_app).join("Fishstrap").join("Versions"));
        roots.push(PathBuf::from(&local_app).join("ExoPanda").join("Versions"));
    }
    roots.push(PathBuf::from(r"C:\Program Files (x86)\Roblox\Versions"));
    roots.push(PathBuf::from(r"C:\Program Files\Roblox\Versions"));

    let mut found: Vec<(SystemTime, RobloxInstall)> = Vec::new();
    for root in roots {
        let Ok(entries) = std::fs::read_dir(&root) else {
            continue;
        };
        for entry in entries.flatten() {
            let dir = entry.path();
            if !dir.is_dir() {
                continue;
            }
            let exe = dir.join("RobloxPlayerBeta.exe");
            if exe.is_file() {
                let mtime = exe
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(UNIX_EPOCH);
                let version_name = dir
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "version".to_string());
                found.push((
                    mtime,
                    RobloxInstall {
                        version_name,
                        exe_path: exe.display().to_string(),
                        dir_path: dir.display().to_string(),
                    },
                ));
            }
        }
    }

    found.sort_by(|a, b| b.0.cmp(&a.0));
    found.into_iter().map(|(_, inst)| inst).collect()
}

/// Downloads (if needed) and runs the official RobloxPlayerInstaller.exe to update the local Roblox client,
/// preventing Error 280 ("Your version of Roblox may be out of date") when launching RobloxPlayerBeta.exe directly.
#[cfg(windows)]
pub fn update_roblox_client(expected_version: Option<&str>) -> Result<Vec<RobloxInstall>, String> {
    use std::io::{Read, Write};
    use std::process::Stdio;
    use std::time::{Duration, Instant};

    // 1. Try existing RobloxPlayerInstaller.exe or RobloxPlayerLauncher.exe in LocalAppData\Roblox
    let mut installer_path: Option<PathBuf> = None;
    if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
        let rbx_root = PathBuf::from(&local_app).join("Roblox");
        for name in ["RobloxPlayerInstaller.exe", "RobloxPlayerLauncher.exe"] {
            let p = rbx_root.join(name);
            if p.is_file() {
                installer_path = Some(p);
                break;
            }
        }
        if installer_path.is_none() {
            if let Ok(entries) = std::fs::read_dir(rbx_root.join("Versions")) {
                for entry in entries.flatten() {
                    for name in ["RobloxPlayerInstaller.exe", "RobloxPlayerLauncher.exe"] {
                        let p = entry.path().join(name);
                        if p.is_file() {
                            installer_path = Some(p);
                            break;
                        }
                    }
                    if installer_path.is_some() {
                        break;
                    }
                }
            }
        }
    }

    // 2. Otherwise download the official installer from Roblox CDN (setup.rbxcdn.com)
    let exe_to_run = if let Some(p) = installer_path {
        p
    } else {
        let tmp_path = std::env::temp_dir().join("RbxMulti_RobloxPlayerInstaller.exe");
        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(60))
            .build();
        let resp = agent
            .get("https://setup.rbxcdn.com/RobloxPlayerInstaller.exe")
            .set("User-Agent", "Roblox/WinInet")
            .call()
            .map_err(|e| format!("Falha ao baixar RobloxPlayerInstaller.exe: {}", e))?;
        let mut bytes = Vec::with_capacity(2 * 1024 * 1024);
        resp.into_reader()
            .take(50 * 1024 * 1024)
            .read_to_end(&mut bytes)
            .map_err(|e| format!("Erro lendo RobloxPlayerInstaller.exe: {}", e))?;
        if bytes.len() < 16_384 {
            return Err("RobloxPlayerInstaller.exe baixado está incompleto.".to_string());
        }
        let mut f = std::fs::File::create(&tmp_path)
            .map_err(|e| format!("Falha ao salvar RobloxPlayerInstaller.exe: {}", e))?;
        f.write_all(&bytes)
            .map_err(|e| format!("Falha ao gravar RobloxPlayerInstaller.exe: {}", e))?;
        tmp_path
    };

    let mut child = Command::new(&exe_to_run)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Falha ao executar atualizador do Roblox: {}", e))?;

    // Wait up to 150s for the installer to complete and the new version folder to appear
    let deadline = Instant::now() + Duration::from_secs(150);
    let mut exited = false;
    while Instant::now() < deadline {
        if !exited {
            if let Ok(Some(_)) = child.try_wait() {
                exited = true;
            }
        }
        let installs = find_roblox_installs();
        if let Some(exp) = expected_version {
            if installs.iter().any(|i| i.version_name.eq_ignore_ascii_case(exp)) && exited {
                std::thread::sleep(Duration::from_millis(800));
                return Ok(find_roblox_installs());
            }
        } else if exited {
            std::thread::sleep(Duration::from_millis(800));
            return Ok(installs);
        }
        std::thread::sleep(Duration::from_millis(1200));
    }

    let final_installs = find_roblox_installs();
    if let Some(exp) = expected_version {
        if final_installs
            .iter()
            .any(|i| i.version_name.eq_ignore_ascii_case(exp))
        {
            return Ok(final_installs);
        }
    }
    Err("Tempo limite aguardando a atualização do cliente Roblox. Tente novamente ou atualize pelo site do Roblox.".to_string())
}

#[cfg(not(windows))]
pub fn update_roblox_client(_expected_version: Option<&str>) -> Result<Vec<RobloxInstall>, String> {
    Ok(find_roblox_installs())
}

pub fn launch_roblox_instance(
    install: Option<&RobloxInstall>,
    auth_ticket: &str,
    target: Option<&ParsedLaunchTarget>,
    job_id: &str,
) -> Result<u32, String> {
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let browser_tracker_id = format!("{}{}", now_ms, (now_ms % 97) + 10);

    let place_launcher_opt = target.map(|t| {
        if !job_id.trim().is_empty() {
            format!(
                "https://assetgame.roblox.com/game/PlaceLauncher.ashx?request=RequestGameJob&browserTrackerId={}&placeId={}&gameId={}&isPlayTogetherGame=false",
                browser_tracker_id,
                t.place_id,
                job_id.trim()
            )
        } else if let Some(code) = &t.private_server_code {
            format!(
                "https://assetgame.roblox.com/game/PlaceLauncher.ashx?request=RequestPrivateGame&browserTrackerId={}&placeId={}&linkCode={}",
                browser_tracker_id,
                t.place_id,
                url_encode_component(code)
            )
        } else {
            format!(
                "https://assetgame.roblox.com/game/PlaceLauncher.ashx?request=RequestGame&browserTrackerId={}&placeId={}&isPlayTogetherGame=false",
                browser_tracker_id,
                t.place_id
            )
        }
    });

    let uri = if let Some(pl) = place_launcher_opt {
        let encoded = url_encode_component(&pl);
        format!(
            "roblox-player:1+launchmode:play+gameinfo:{}+launchtime:{}+placelauncherurl:{}+browsertrackerid:{}+robloxLocale:pt_br+gameLocale:pt_br",
            auth_ticket, now_ms, encoded, browser_tracker_id
        )
    } else {
        format!(
            "roblox-player:1+launchmode:app+gameinfo:{}+launchtime:{}+browsertrackerid:{}+robloxLocale:pt_br+gameLocale:pt_br",
            auth_ticket, now_ms, browser_tracker_id
        )
    };

    if let Some(inst) = install {
        use std::process::Stdio;
        let mut cmd = Command::new(&inst.exe_path);
        cmd.current_dir(&inst.dir_path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .arg(&uri);
        let child = cmd
            .spawn()
            .map_err(|e| format!("Falha ao iniciar RobloxPlayerBeta.exe: {}", e))?;
        return Ok(child.id());
    }

    // Fallback: launch via OS roblox-player protocol handler
    open_url_in_browser(&uri)?;
    Ok(0)
}

pub fn open_url_in_browser(url: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn()
            .map_err(|e| format!("Não foi possível abrir o navegador: {}", e))?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = url;
        Ok(())
    }
}

#[cfg(windows)]
pub fn enumerate_roblox_instances() -> Vec<RunningInstance> {
    use std::collections::HashMap;
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM, RECT};
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcessId, GetPriorityClass, OpenProcess, QueryFullProcessImageNameW,
        BELOW_NORMAL_PRIORITY_CLASS, IDLE_PRIORITY_CLASS, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetClassNameW, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId,
        IsIconic, IsWindowVisible,
    };

    struct ScoredInstance {
        score: i32,
        inst: RunningInstance,
    }

    struct EnumCtx {
        own_pid: u32,
        pid_cache: HashMap<u32, (bool, bool, String)>,
        scored: Vec<ScoredInstance>,
    }

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> i32 {
        let visible = IsWindowVisible(hwnd) != 0;
        let minimized = IsIconic(hwnd) != 0;
        if !visible && !minimized {
            return 1;
        }

        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        let ctx = &mut *(lparam as *mut EnumCtx);
        if pid == 0 || pid == ctx.own_pid {
            return 1;
        }

        let mut class_buf = [0u16; 128];
        let class_len = GetClassNameW(hwnd, class_buf.as_mut_ptr(), class_buf.len() as i32);
        let class_name = if class_len > 0 {
            OsString::from_wide(&class_buf[..class_len as usize])
                .to_string_lossy()
                .into_owned()
        } else {
            String::new()
        };

        let is_roblox_class = class_name.eq_ignore_ascii_case("WINDOWSCLIENT");
        let is_app_frame = class_name.eq_ignore_ascii_case("ApplicationFrameWindow");

        let (is_roblox_exe, low_priority, exe_path) = if let Some(cached) = ctx.pid_cache.get(&pid)
        {
            cached.clone()
        } else {
            let mut path_str = String::new();
            let mut is_rbx = false;
            let mut low_prio = false;
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if !handle.is_null() {
                let mut path_buf = [0u16; 520];
                let mut path_len = path_buf.len() as u32;
                let ok =
                    QueryFullProcessImageNameW(handle, 0, path_buf.as_mut_ptr(), &mut path_len);
                if ok != 0 && path_len > 0 {
                    path_str = OsString::from_wide(&path_buf[..path_len as usize])
                        .to_string_lossy()
                        .into_owned();
                    let lower = path_str.to_ascii_lowercase();
                    is_rbx = lower.ends_with("robloxplayerbeta.exe")
                        || lower.ends_with("windows10universal.exe");
                    if is_rbx || is_roblox_class {
                        let prio = GetPriorityClass(handle);
                        low_prio =
                            prio == BELOW_NORMAL_PRIORITY_CLASS || prio == IDLE_PRIORITY_CLASS;
                    }
                }
                CloseHandle(handle);
            }
            if !is_rbx {
                path_str.clear();
            }
            ctx.pid_cache
                .insert(pid, (is_rbx, low_prio, path_str.clone()));
            (is_rbx, low_prio, path_str)
        };

        if !is_roblox_exe && !is_roblox_class && !is_app_frame {
            return 1;
        }

        let mut title_buf = [0u16; 128];
        let got = GetWindowTextW(hwnd, title_buf.as_mut_ptr(), title_buf.len() as i32);
        let title = if got > 0 {
            OsString::from_wide(&title_buf[..got as usize])
                .to_string_lossy()
                .into_owned()
        } else {
            String::new()
        };

        let is_uwp_roblox = is_app_frame && title == "Roblox";
        if !is_roblox_exe && !is_roblox_class && !is_uwp_roblox {
            return 1;
        }

        // Skip tiny/invisible helper windows (AdPlayer, WebView, GDI+, splash helpers)
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let _ = GetWindowRect(hwnd, &mut rect);
        let w = rect.right - rect.left;
        let h = rect.bottom - rect.top;
        if !minimized && !is_roblox_class && (w < 160 || h < 120) {
            return 1;
        }
        // Reject helper windows belonging to RobloxPlayerBeta that have no title and aren't WINDOWSCLIENT
        if is_roblox_exe && !is_roblox_class && title.is_empty() && !minimized {
            return 1;
        }

        let mut score = 0i32;
        if is_roblox_class {
            score += 100;
        }
        if title == "Roblox" {
            score += 40;
        } else if !title.is_empty() {
            score += 10;
        }
        if minimized || (w >= 300 && h >= 200) {
            score += 30;
        }

        let display_title = if title.is_empty() {
            "Roblox".to_string()
        } else {
            title
        };
        let display_exe = if exe_path.is_empty() {
            "RobloxPlayerBeta.exe (detectado automaticamente)".to_string()
        } else {
            exe_path
        };

        if let Some(existing) = ctx.scored.iter_mut().find(|x| x.inst.pid == pid) {
            if score > existing.score {
                existing.score = score;
                existing.inst = RunningInstance {
                    pid,
                    hwnd: hwnd as isize,
                    title: display_title,
                    exe_path: display_exe,
                    linked_account: None,
                    low_priority,
                };
            }
        } else {
            ctx.scored.push(ScoredInstance {
                score,
                inst: RunningInstance {
                    pid,
                    hwnd: hwnd as isize,
                    title: display_title,
                    exe_path: display_exe,
                    linked_account: None,
                    low_priority,
                },
            });
        }
        1
    }

    let mut ctx = EnumCtx {
        own_pid: unsafe { GetCurrentProcessId() },
        pid_cache: HashMap::with_capacity(48),
        scored: Vec::new(),
    };
    unsafe {
        EnumWindows(Some(enum_proc), (&mut ctx as *mut EnumCtx) as LPARAM);
    }
    ctx.scored.sort_by_key(|s| s.inst.pid);
    ctx.scored.into_iter().map(|s| s.inst).collect()
}

#[cfg(not(windows))]
pub fn enumerate_roblox_instances() -> Vec<RunningInstance> {
    Vec::new()
}

#[cfg(windows)]
pub fn focus_window(hwnd_val: isize) {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AllowSetForegroundWindow, BringWindowToTop, IsIconic, SetForegroundWindow, ShowWindow,
        ASFW_ANY, SW_RESTORE, SW_SHOW,
    };
    if hwnd_val == 0 {
        return;
    }
    let hwnd = hwnd_val as HWND;
    unsafe {
        if IsIconic(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
        } else {
            ShowWindow(hwnd, SW_SHOW);
        }
        AllowSetForegroundWindow(ASFW_ANY);
        BringWindowToTop(hwnd);
        SetForegroundWindow(hwnd);
    }
}

#[cfg(not(windows))]
pub fn focus_window(_hwnd_val: isize) {}

/// Brings the target Roblox window to the foreground and draws a bright green click-through
/// border + label badge around it for ~2.8 seconds so the user can immediately recognize it.
#[cfg(windows)]
pub fn highlight_and_focus_window(hwnd_val: isize, label: &str) {
    use std::cell::RefCell;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::thread;
    use std::time::{Duration, Instant};

    static HIGHLIGHT_GEN: AtomicU64 = AtomicU64::new(0);

    if hwnd_val == 0 {
        return;
    }
    let my_gen = HIGHLIGHT_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    let label_owned = label.to_string();

    // Immediate non-blocking foreground hint from our active foreground thread
    focus_window(hwnd_val);

    thread::spawn(move || {
        use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
        use windows::Win32::Graphics::Gdi::{
            BeginPaint, ClientToScreen, CreateFontW, CreateSolidBrush, DeleteObject, DrawTextW,
            EndPaint, FillRect, FrameRect, SelectObject, SetBkMode, SetTextColor,
            CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH,
            DT_CENTER, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, FF_SWISS, FW_BOLD, HBRUSH,
            HGDIOBJ, OUT_DEFAULT_PRECIS, PAINTSTRUCT, TRANSPARENT,
        };
        use windows::Win32::System::LibraryLoader::GetModuleHandleW;
        use windows::Win32::UI::WindowsAndMessaging::{
            CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect,
            GetWindowRect, IsIconic, IsWindow, IsZoomed, PeekMessageW, RegisterClassW,
            SetLayeredWindowAttributes, SetWindowPos, ShowWindow, TranslateMessage,
            HWND_TOPMOST, LWA_ALPHA, MSG, PM_REMOVE, SWP_NOACTIVATE, SWP_SHOWWINDOW,
            SW_SHOWNOACTIVATE, WINDOW_EX_STYLE, WM_ERASEBKGND, WM_PAINT, WNDCLASSW,
            WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT,
            WS_POPUP, WS_VISIBLE,
        };
        use windows_core::{w, PCWSTR};

        // Ensure the target Roblox window reliably comes to the foreground (even if previously minimized)
        unsafe {
            let _ = force_foreground(hwnd_val as windows_sys::Win32::Foundation::HWND);
        }

        if HIGHLIGHT_GEN.load(Ordering::SeqCst) != my_gen {
            return;
        }

        let target_hwnd = HWND(hwnd_val as *mut core::ffi::c_void);
        if unsafe { !IsWindow(Some(target_hwnd)).as_bool() } {
            return;
        }

        thread_local! {
            static BADGE_TEXT: RefCell<String> = const { RefCell::new(String::new()) };
        }
        BADGE_TEXT.with(|cell| {
            *cell.borrow_mut() = label_owned.clone();
        });

        // Compute visible bounds (strips Win10/11 invisible shadow and handles maximized windows cleanly)
        unsafe fn visible_bounds(hwnd: HWND) -> Option<(i32, i32, i32, i32, i32)> {
            if !IsWindow(Some(hwnd)).as_bool() || IsIconic(hwnd).as_bool() {
                return None;
            }
            let mut wr = RECT::default();
            if GetWindowRect(hwnd, &mut wr).is_err() {
                return None;
            }
            let mut cr = RECT::default();
            if GetClientRect(hwnd, &mut cr).is_ok() && cr.right > 40 && cr.bottom > 40 {
                let mut tl = POINT { x: 0, y: 0 };
                let mut br = POINT {
                    x: cr.right,
                    y: cr.bottom,
                };
                if ClientToScreen(hwnd, &mut tl).as_bool() && ClientToScreen(hwnd, &mut br).as_bool()
                {
                    let left = tl.x.max(wr.left);
                    let right = br.x.min(wr.right);
                    let bottom = br.y.min(wr.bottom);
                    let top = if IsZoomed(hwnd).as_bool() {
                        let pad = (tl.x - wr.left).clamp(0, 16);
                        wr.top + pad
                    } else {
                        wr.top
                    };
                    if right - left >= 80 && bottom - top >= 60 {
                        return Some((left, top, right, bottom, tl.y.max(top)));
                    }
                }
            }
            if wr.right - wr.left >= 80 && wr.bottom - wr.top >= 60 {
                Some((wr.left, wr.top, wr.right, wr.bottom, wr.top + 32))
            } else {
                None
            }
        }

        unsafe extern "system" fn border_wnd_proc(
            hwnd: HWND,
            msg: u32,
            wparam: WPARAM,
            lparam: LPARAM,
        ) -> LRESULT {
            match msg {
                WM_PAINT => {
                    let mut ps = PAINTSTRUCT::default();
                    let hdc = BeginPaint(hwnd, &mut ps);
                    let mut rc = RECT::default();
                    let _ = GetClientRect(hwnd, &mut rc);
                    let brush = CreateSolidBrush(COLORREF(0x0066E01E)); // Bright emerald green #1EE066
                    FillRect(hdc, &rc, brush);
                    let _ = DeleteObject(HGDIOBJ(brush.0));
                    let _ = EndPaint(hwnd, &ps);
                    LRESULT(0)
                }
                WM_ERASEBKGND => LRESULT(1),
                _ => DefWindowProcW(hwnd, msg, wparam, lparam),
            }
        }

        unsafe extern "system" fn badge_wnd_proc(
            hwnd: HWND,
            msg: u32,
            wparam: WPARAM,
            lparam: LPARAM,
        ) -> LRESULT {
            match msg {
                WM_PAINT => {
                    let mut ps = PAINTSTRUCT::default();
                    let hdc = BeginPaint(hwnd, &mut ps);
                    let mut rc = RECT::default();
                    let _ = GetClientRect(hwnd, &mut rc);

                    let bg_brush = CreateSolidBrush(COLORREF(0x0066E01E)); // #1EE066
                    let border_brush = CreateSolidBrush(COLORREF(0x0024590C)); // Deep emerald outline
                    FillRect(hdc, &rc, bg_brush);
                    FrameRect(hdc, &rc, border_brush);
                    let inner = RECT {
                        left: rc.left + 1,
                        top: rc.top + 1,
                        right: rc.right - 1,
                        bottom: rc.bottom - 1,
                    };
                    FrameRect(hdc, &inner, border_brush);

                    let font_face = w!("Segoe UI");
                    let hfont = CreateFontW(
                        -17,
                        0,
                        0,
                        0,
                        FW_BOLD.0 as i32,
                        0,
                        0,
                        0,
                        DEFAULT_CHARSET,
                        OUT_DEFAULT_PRECIS,
                        CLIP_DEFAULT_PRECIS,
                        CLEARTYPE_QUALITY,
                        (DEFAULT_PITCH.0 | FF_SWISS.0) as u32,
                        font_face,
                    );
                    let old_font = SelectObject(hdc, HGDIOBJ(hfont.0));
                    SetBkMode(hdc, TRANSPARENT);
                    SetTextColor(hdc, COLORREF(0x00122806)); // Ultra-high-contrast dark green text

                    let mut text_u16: Vec<u16> = BADGE_TEXT.with(|cell| {
                        cell.borrow().encode_utf16().collect()
                    });
                    DrawTextW(
                        hdc,
                        &mut text_u16,
                        &mut rc,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );

                    SelectObject(hdc, old_font);
                    let _ = DeleteObject(HGDIOBJ(hfont.0));
                    let _ = DeleteObject(HGDIOBJ(bg_brush.0));
                    let _ = DeleteObject(HGDIOBJ(border_brush.0));
                    let _ = EndPaint(hwnd, &ps);
                    LRESULT(0)
                }
                WM_ERASEBKGND => LRESULT(1),
                _ => DefWindowProcW(hwnd, msg, wparam, lparam),
            }
        }

        let Ok(hinstance) = (unsafe { GetModuleHandleW(None) }) else {
            return;
        };

        let border_class = w!("RbxMultiHighlightBorderV1");
        let badge_class = w!("RbxMultiHighlightBadgeV1");

        unsafe {
            let wc_border = WNDCLASSW {
                lpfnWndProc: Some(border_wnd_proc),
                hInstance: hinstance.into(),
                hbrBackground: HBRUSH::default(),
                lpszClassName: border_class,
                ..Default::default()
            };
            let _ = RegisterClassW(&wc_border);

            let wc_badge = WNDCLASSW {
                lpfnWndProc: Some(badge_wnd_proc),
                hInstance: hinstance.into(),
                hbrBackground: HBRUSH::default(),
                lpszClassName: badge_class,
                ..Default::default()
            };
            let _ = RegisterClassW(&wc_badge);
        }

        let Some((mut left, mut top, mut right, mut bottom, mut client_top)) =
            (unsafe { visible_bounds(target_hwnd) })
        else {
            return;
        };

        let ex_style: WINDOW_EX_STYLE = WS_EX_TOPMOST
            | WS_EX_TOOLWINDOW
            | WS_EX_NOACTIVATE
            | WS_EX_TRANSPARENT
            | WS_EX_LAYERED;
        let style = WS_POPUP | WS_VISIBLE;
        let thick: i32 = 8;
        let badge_w: i32 = (label_owned.chars().count() as i32 * 10 + 40).clamp(150, 360);
        let badge_h: i32 = 34;

        let create_strip = |class: PCWSTR, x: i32, y: i32, w: i32, h: i32| -> Option<HWND> {
            let hwnd = unsafe {
                CreateWindowExW(
                    ex_style,
                    class,
                    w!(""),
                    style,
                    x,
                    y,
                    w.max(1),
                    h.max(1),
                    None,
                    None,
                    Some(hinstance.into()),
                    None,
                )
            }
            .ok()?;
            unsafe {
                let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 245, LWA_ALPHA);
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
            Some(hwnd)
        };

        let w = (right - left).max(thick * 2);
        let h = (bottom - top).max(thick * 2);
        let side_h = (h - thick * 2).max(1);
        let badge_x = left + thick + 10;
        let badge_y = (client_top + 10).min(bottom - thick - badge_h - 4).max(top + thick + 6);

        let Some(w_top) = create_strip(border_class, left, top, w, thick) else {
            return;
        };
        let Some(w_bot) = create_strip(border_class, left, bottom - thick, w, thick) else {
            unsafe {
                let _ = DestroyWindow(w_top);
            }
            return;
        };
        let Some(w_left) = create_strip(border_class, left, top + thick, thick, side_h) else {
            unsafe {
                let _ = DestroyWindow(w_top);
                let _ = DestroyWindow(w_bot);
            }
            return;
        };
        let Some(w_right) = create_strip(border_class, right - thick, top + thick, thick, side_h)
        else {
            unsafe {
                let _ = DestroyWindow(w_top);
                let _ = DestroyWindow(w_bot);
                let _ = DestroyWindow(w_left);
            }
            return;
        };
        let w_badge = create_strip(badge_class, badge_x, badge_y, badge_w, badge_h);

        let all_windows: [Option<HWND>; 5] = [
            Some(w_top),
            Some(w_bot),
            Some(w_left),
            Some(w_right),
            w_badge,
        ];

        let total_ms: u64 = 2800;
        let fade_ms: u64 = 420;
        let start = Instant::now();

        loop {
            // Drain Win32 messages so WM_PAINT renders crisp borders & label immediately
            unsafe {
                let mut msg = MSG::default();
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }

            let elapsed_ms = start.elapsed().as_millis() as u64;
            if elapsed_ms >= total_ms || HIGHLIGHT_GEN.load(Ordering::SeqCst) != my_gen {
                break;
            }

            let Some((nl, nt, nr, nb, nct)) = (unsafe { visible_bounds(target_hwnd) }) else {
                break;
            };

            if nl != left || nt != top || nr != right || nb != bottom || nct != client_top {
                left = nl;
                top = nt;
                right = nr;
                bottom = nb;
                client_top = nct;

                let nw = (right - left).max(thick * 2);
                let nh = (bottom - top).max(thick * 2);
                let nside_h = (nh - thick * 2).max(1);
                let nbx = left + thick + 10;
                let nby = (client_top + 10)
                    .min(bottom - thick - badge_h - 4)
                    .max(top + thick + 6);
                let flags = SWP_NOACTIVATE | SWP_SHOWWINDOW;
                unsafe {
                    let _ = SetWindowPos(w_top, Some(HWND_TOPMOST), left, top, nw, thick, flags);
                    let _ = SetWindowPos(
                        w_bot,
                        Some(HWND_TOPMOST),
                        left,
                        bottom - thick,
                        nw,
                        thick,
                        flags,
                    );
                    let _ = SetWindowPos(
                        w_left,
                        Some(HWND_TOPMOST),
                        left,
                        top + thick,
                        thick,
                        nside_h,
                        flags,
                    );
                    let _ = SetWindowPos(
                        w_right,
                        Some(HWND_TOPMOST),
                        right - thick,
                        top + thick,
                        thick,
                        nside_h,
                        flags,
                    );
                    if let Some(wb) = w_badge {
                        let _ = SetWindowPos(
                            wb,
                            Some(HWND_TOPMOST),
                            nbx,
                            nby,
                            badge_w,
                            badge_h,
                            flags,
                        );
                    }
                }
            }

            // Smooth eye-catching pulse, then gentle fade-out at the end
            let alpha: u8 = if elapsed_ms > total_ms - fade_ms {
                let rem = (total_ms - elapsed_ms) as f32 / (fade_ms as f32);
                (rem.clamp(0.0, 1.0) * 240.0) as u8
            } else {
                let phase = (elapsed_ms as f32 / 1000.0) * std::f32::consts::TAU * 1.4;
                let wave = 0.5 + 0.5 * phase.cos(); // 0..1
                (175.0 + wave * 80.0) as u8
            };

            for wnd in all_windows.into_iter().flatten() {
                unsafe {
                    let _ = SetLayeredWindowAttributes(wnd, COLORREF(0), alpha, LWA_ALPHA);
                }
            }

            thread::sleep(Duration::from_millis(28));
        }

        for wnd in all_windows.into_iter().flatten() {
            unsafe {
                let _ = DestroyWindow(wnd);
            }
        }
    });
}

#[cfg(not(windows))]
pub fn highlight_and_focus_window(_hwnd_val: isize, _label: &str) {}

#[cfg(windows)]
pub fn get_foreground_pid() -> u32 {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowThreadProcessId,
    };
    let fg = unsafe { GetForegroundWindow() };
    if fg.is_null() {
        return 0;
    }
    let mut pid: u32 = 0;
    unsafe {
        GetWindowThreadProcessId(fg, &mut pid);
    }
    pid
}

#[cfg(not(windows))]
pub fn get_foreground_pid() -> u32 {
    0
}

#[cfg(windows)]
pub fn is_process_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    use windows_sys::Win32::Foundation::{CloseHandle, STILL_ACTIVE};
    use windows_sys::Win32::System::Threading::{
        GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        return false;
    }
    let mut exit_code: u32 = 0;
    let ok = unsafe { GetExitCodeProcess(handle, &mut exit_code) };
    unsafe {
        CloseHandle(handle);
    }
    ok != 0 && exit_code == STILL_ACTIVE as u32
}

#[cfg(not(windows))]
pub fn is_process_alive(_pid: u32) -> bool {
    false
}

#[cfg(windows)]
pub fn close_instance(pid: u32) -> Result<(), String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};
    let handle = unsafe { OpenProcess(PROCESS_TERMINATE, 0, pid) };
    if handle.is_null() {
        return Err(format!("Sem permissão para encerrar PID {}.", pid));
    }
    let ok = unsafe { TerminateProcess(handle, 0) };
    unsafe {
        CloseHandle(handle);
    }
    if ok != 0 {
        Ok(())
    } else {
        Err(format!("Falha ao encerrar PID {}.", pid))
    }
}

#[cfg(not(windows))]
pub fn close_instance(_pid: u32) -> Result<(), String> {
    Ok(())
}

#[cfg(windows)]
pub fn set_process_low_priority(pid: u32, low: bool) -> Result<(), String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, SetPriorityClass, BELOW_NORMAL_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS,
        PROCESS_SET_INFORMATION,
    };
    let handle = unsafe { OpenProcess(PROCESS_SET_INFORMATION, 0, pid) };
    if handle.is_null() {
        return Err(format!("Não foi possível ajustar prioridade do PID {}.", pid));
    }
    let class = if low {
        BELOW_NORMAL_PRIORITY_CLASS
    } else {
        NORMAL_PRIORITY_CLASS
    };
    let ok = unsafe { SetPriorityClass(handle, class) };
    unsafe {
        CloseHandle(handle);
    }
    if ok != 0 {
        Ok(())
    } else {
        Err("SetPriorityClass falhou.".to_string())
    }
}

#[cfg(not(windows))]
pub fn set_process_low_priority(_pid: u32, _low: bool) -> Result<(), String> {
    Ok(())
}

/// Applies per-account CPU priority and Windows EcoQoS (Efficiency Mode) to a running Roblox process.
#[cfg(windows)]
pub fn apply_process_eco_mode(pid: u32, eco: bool, low_cpu: bool) -> Result<(), String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, ProcessPowerThrottling, SetPriorityClass, SetProcessInformation,
        BELOW_NORMAL_PRIORITY_CLASS, IDLE_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS,
        PROCESS_POWER_THROTTLING_CURRENT_VERSION, PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
        PROCESS_POWER_THROTTLING_STATE, PROCESS_SET_INFORMATION,
    };

    if pid == 0 {
        return Ok(());
    }
    let handle = unsafe { OpenProcess(PROCESS_SET_INFORMATION, 0, pid) };
    if handle.is_null() {
        return Err(format!("Não foi possível ajustar modo económico do PID {}.", pid));
    }

    let prio_class = if eco {
        IDLE_PRIORITY_CLASS
    } else if low_cpu {
        BELOW_NORMAL_PRIORITY_CLASS
    } else {
        NORMAL_PRIORITY_CLASS
    };
    let ok = unsafe { SetPriorityClass(handle, prio_class) };

    let enable_eco_qos = eco || low_cpu;
    let mut state = PROCESS_POWER_THROTTLING_STATE {
        Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
        StateMask: if enable_eco_qos {
            PROCESS_POWER_THROTTLING_EXECUTION_SPEED
        } else {
            0
        },
    };
    unsafe {
        let _ = SetProcessInformation(
            handle,
            ProcessPowerThrottling,
            &mut state as *mut _ as *const _,
            std::mem::size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
        );
        CloseHandle(handle);
    }

    if ok != 0 {
        Ok(())
    } else {
        Err("SetPriorityClass falhou.".to_string())
    }
}

#[cfg(not(windows))]
pub fn apply_process_eco_mode(_pid: u32, _eco: bool, _low_cpu: bool) -> Result<(), String> {
    Ok(())
}

/// Resizes a Roblox window to a target resolution (client/outer dimensions clamped to monitor)
/// without stealing focus so users can choose lightweight or HD window presets per account or globally.
#[cfg(windows)]
pub fn set_window_resolution(hwnd_val: isize, width: i32, height: i32) -> bool {
    use windows_sys::Win32::Foundation::{HWND, RECT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AdjustWindowRectEx, GetSystemMetrics, GetWindowLongW, IsIconic, IsWindow, IsZoomed,
        SetWindowPos, ShowWindow, GWL_EXSTYLE, GWL_STYLE, SM_CXSCREEN, SM_CYSCREEN, SWP_NOACTIVATE,
        SWP_NOMOVE, SWP_NOZORDER, SW_RESTORE,
    };
    if hwnd_val == 0 {
        return false;
    }
    let hwnd = hwnd_val as HWND;
    unsafe {
        if IsWindow(hwnd) == 0 || IsIconic(hwnd) != 0 {
            return false;
        }
        if IsZoomed(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
        }
        let max_w = GetSystemMetrics(SM_CXSCREEN).max(1280);
        let max_h = GetSystemMetrics(SM_CYSCREEN).max(720);
        let target_w = width.clamp(320, max_w);
        let target_h = height.clamp(220, max_h);

        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        let mut rc = RECT {
            left: 0,
            top: 0,
            right: target_w,
            bottom: target_h,
        };
        let (outer_w, outer_h) = if AdjustWindowRectEx(&mut rc, style, 0, ex_style) != 0 {
            (
                (rc.right - rc.left).clamp(320, max_w),
                (rc.bottom - rc.top).clamp(220, max_h),
            )
        } else {
            (target_w, target_h)
        };

        SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            0,
            0,
            outer_w,
            outer_h,
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        ) != 0
    }
}

#[cfg(not(windows))]
pub fn set_window_resolution(_hwnd_val: isize, _width: i32, _height: i32) -> bool {
    false
}

#[cfg(windows)]
pub fn tile_roblox_windows(instances: &[RunningInstance]) -> usize {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, SetWindowPos, ShowWindow, SM_CXSCREEN, SM_CYSCREEN, SWP_NOACTIVATE,
        SWP_NOZORDER, SW_RESTORE,
    };

    if instances.is_empty() {
        return 0;
    }

    let screen_w = unsafe { GetSystemMetrics(SM_CXSCREEN) }.max(1280);
    let screen_h = (unsafe { GetSystemMetrics(SM_CYSCREEN) } - 48).max(720);

    let count = instances.len();
    let cols = (count as f32).sqrt().ceil() as i32;
    let rows = ((count as f32) / (cols as f32)).ceil() as i32;
    let pad = 6;
    let cell_w = (screen_w - pad * (cols + 1)) / cols.max(1);
    let cell_h = (screen_h - pad * (rows + 1)) / rows.max(1);

    let mut tiled = 0usize;
    for (idx, inst) in instances.iter().enumerate() {
        if inst.hwnd == 0 {
            continue;
        }
        let col = (idx as i32) % cols;
        let row = (idx as i32) / cols;
        let x = pad + col * (cell_w + pad);
        let y = pad + row * (cell_h + pad);
        let hwnd = inst.hwnd as HWND;
        unsafe {
            ShowWindow(hwnd, SW_RESTORE);
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                x,
                y,
                cell_w,
                cell_h,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
        tiled += 1;
    }
    tiled
}

#[cfg(not(windows))]
pub fn tile_roblox_windows(_instances: &[RunningInstance]) -> usize {
    0
}

#[cfg(windows)]
pub fn minimize_all_roblox_windows(instances: &[RunningInstance]) -> usize {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_MINIMIZE};

    let mut count = 0usize;
    for inst in instances {
        if inst.hwnd != 0 {
            unsafe {
                ShowWindow(inst.hwnd as HWND, SW_MINIMIZE);
            }
            count += 1;
        }
    }
    count
}

#[cfg(not(windows))]
pub fn minimize_all_roblox_windows(_instances: &[RunningInstance]) -> usize {
    0
}

#[cfg(windows)]
pub fn restore_all_roblox_windows(instances: &[RunningInstance]) -> usize {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_RESTORE};

    let mut count = 0usize;
    for inst in instances {
        if inst.hwnd != 0 {
            unsafe {
                ShowWindow(inst.hwnd as HWND, SW_RESTORE);
            }
            count += 1;
        }
    }
    count
}

#[cfg(not(windows))]
pub fn restore_all_roblox_windows(_instances: &[RunningInstance]) -> usize {
    0
}

#[cfg(windows)]
pub fn minimize_window(hwnd_val: isize) {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_MINIMIZE};

    if hwnd_val != 0 {
        unsafe {
            ShowWindow(hwnd_val as HWND, SW_MINIMIZE);
        }
    }
}

#[cfg(not(windows))]
pub fn minimize_window(_hwnd_val: isize) {}

pub fn resize_all_roblox_windows(instances: &[RunningInstance], width: i32, height: i32) -> usize {
    let mut count = 0usize;
    for inst in instances {
        if inst.hwnd != 0 && set_window_resolution(inst.hwnd, width, height) {
            count += 1;
        }
    }
    count
}

#[cfg(windows)]
pub fn is_f8_pressed_global() -> bool {
    use std::sync::atomic::{AtomicBool, Ordering};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_F8};
    static WAS_DOWN: AtomicBool = AtomicBool::new(false);
    let down = (unsafe { GetAsyncKeyState(VK_F8 as i32) } as u16 & 0x8000) != 0;
    let prev = WAS_DOWN.swap(down, Ordering::Relaxed);
    down && !prev
}

#[cfg(not(windows))]
pub fn is_f8_pressed_global() -> bool {
    false
}

#[derive(Debug, Clone, Default)]
pub struct AntiAfkPulseReport {
    pub pulsed: usize,
    pub skipped_active_fg: usize,
    pub focus_failed: usize,
}

/// Fast thread-safe non-cryptographic PRNG seeded from system nanoseconds for natural Anti-AFK jitter.
pub fn rand_u64() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};
    static STATE: AtomicU64 = AtomicU64::new(0);

    let mut s = STATE.load(Ordering::Relaxed);
    if s == 0 {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        s = nanos ^ 0xA076_1D64_78BD_642F;
        if s == 0 {
            s = 0x9E37_79B9_7F4A_7C15;
        }
    }
    // xorshift64*
    s ^= s >> 12;
    s ^= s << 25;
    s ^= s >> 27;
    STATE.store(s, Ordering::Relaxed);
    s.wrapping_mul(0x2545_F491_4F6C_DD1D)
}

pub fn rand_range_u64(min: u64, max: u64) -> u64 {
    if max <= min {
        return min;
    }
    let span = max - min + 1;
    min + (rand_u64() % span)
}

pub fn pick_varied_afk_key(base: AntiAfkKey) -> AntiAfkKey {
    let roll = rand_range_u64(0, 99);
    if roll < 55 {
        AntiAfkKey::Space
    } else if roll < 80 {
        AntiAfkKey::MoveWS
    } else if roll < 95 {
        AntiAfkKey::RotateArrows
    } else {
        base
    }
}

#[cfg(windows)]
fn get_user_idle_ms() -> u64 {
    use windows_sys::Win32::System::SystemInformation::GetTickCount;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    let mut lii = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    let ok = unsafe { GetLastInputInfo(&mut lii) };
    if ok == 0 {
        return u64::MAX;
    }
    let now = unsafe { GetTickCount() };
    now.wrapping_sub(lii.dwTime) as u64
}

#[cfg(windows)]
unsafe fn force_foreground(hwnd: windows_sys::Win32::Foundation::HWND) -> bool {
    use std::thread;
    use std::time::Duration;
    use windows_sys::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AllowSetForegroundWindow, BringWindowToTop, GetForegroundWindow, GetWindowThreadProcessId,
        IsIconic, IsWindow, PeekMessageW, SetForegroundWindow, ShowWindow, SwitchToThisWindow,
        ASFW_ANY, MSG, PM_NOREMOVE, SW_RESTORE, SW_SHOW,
    };

    if hwnd.is_null() || IsWindow(hwnd) == 0 {
        return false;
    }

    // Ensure this worker thread has a Win32 message queue so AttachThreadInput succeeds reliably
    let mut dummy_msg: MSG = std::mem::zeroed();
    PeekMessageW(&mut dummy_msg, std::ptr::null_mut(), 0, 0, PM_NOREMOVE);

    if IsIconic(hwnd) != 0 {
        ShowWindow(hwnd, SW_RESTORE);
        thread::sleep(Duration::from_millis(60));
    }

    let fg = GetForegroundWindow();
    if fg == hwnd {
        return true;
    }

    AllowSetForegroundWindow(ASFW_ANY);

    let cur_tid = GetCurrentThreadId();
    let mut fg_pid: u32 = 0;
    let fg_tid = if !fg.is_null() {
        GetWindowThreadProcessId(fg, &mut fg_pid)
    } else {
        0
    };
    let mut tgt_pid: u32 = 0;
    let tgt_tid = GetWindowThreadProcessId(hwnd, &mut tgt_pid);

    let attached_fg = if fg_tid != 0 && fg_tid != cur_tid {
        AttachThreadInput(cur_tid, fg_tid, 1) != 0
    } else {
        false
    };
    let attached_tgt = if tgt_tid != 0 && tgt_tid != cur_tid && tgt_tid != fg_tid {
        AttachThreadInput(cur_tid, tgt_tid, 1) != 0
    } else {
        false
    };

    // Never send Alt (VK_MENU) here: releasing Alt activates Windows' menu loop / Alt+Space and swallows jumps!
    BringWindowToTop(hwnd);
    ShowWindow(hwnd, SW_SHOW);
    SetForegroundWindow(hwnd);

    let mut focused = false;
    for _ in 0..8 {
        if GetForegroundWindow() == hwnd {
            focused = true;
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }

    if !focused {
        SwitchToThisWindow(hwnd, 1);
        BringWindowToTop(hwnd);
        SetForegroundWindow(hwnd);
        for _ in 0..7 {
            if GetForegroundWindow() == hwnd {
                focused = true;
                break;
            }
            thread::sleep(Duration::from_millis(20));
        }
    }

    if attached_tgt {
        AttachThreadInput(cur_tid, tgt_tid, 0);
    }
    if attached_fg {
        AttachThreadInput(cur_tid, fg_tid, 0);
    }

    focused || GetForegroundWindow() == hwnd
}

#[cfg(windows)]
fn hardware_scancode(vk: u16) -> u16 {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        MapVirtualKeyW, VK_LEFT, VK_RIGHT, VK_S, VK_SPACE, VK_W,
    };
    match vk {
        VK_SPACE => 0x39,
        VK_W => 0x11,
        VK_S => 0x1F,
        VK_LEFT => 0x4B,
        VK_RIGHT => 0x4D,
        _ => unsafe { MapVirtualKeyW(vk as u32, 0) as u16 },
    }
}

#[cfg(windows)]
unsafe fn send_scancode_key_tap(vk: u16, extended: bool, hold_ms: u64) {
    use std::thread;
    use std::time::Duration;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
        KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE,
    };

    let scan = hardware_scancode(vk);
    let base_flags = KEYEVENTF_SCANCODE | if extended { KEYEVENTF_EXTENDEDKEY } else { 0 };
    let mut down = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: 0,
                wScan: scan,
                dwFlags: base_flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let mut up = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: 0,
                wScan: scan,
                dwFlags: base_flags | KEYEVENTF_KEYUP,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    SendInput(1, &mut down, std::mem::size_of::<INPUT>() as i32);
    thread::sleep(Duration::from_millis(hold_ms));
    SendInput(1, &mut up, std::mem::size_of::<INPUT>() as i32);
}

#[cfg(windows)]
pub fn send_anti_afk_pulse(
    instances: &[RunningInstance],
    method: AntiAfkMethod,
    key: AntiAfkKey,
    only_background: bool,
    humanize: bool,
    vary_action: bool,
) -> AntiAfkPulseReport {
    use std::thread;
    use std::time::Duration;
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_MOVE, MOUSEINPUT, VK_LEFT, VK_RIGHT,
        VK_S, VK_SPACE, VK_W,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, IsIconic, PostMessageW, ShowWindow, SW_MINIMIZE, WM_ACTIVATE,
        WM_KEYDOWN, WM_KEYUP, WM_MOUSEMOVE, WM_SETFOCUS,
    };

    let prev_fg = unsafe { GetForegroundWindow() };
    let user_idle_ms = get_user_idle_ms();
    let mut report = AntiAfkPulseReport::default();
    let use_focus = matches!(method, AntiAfkMethod::FocusPulse | AntiAfkMethod::Hybrid);

    // Build target list and optionally shuffle order so multi-window pulses aren't always 1 -> 2 -> 3
    let mut ordered: Vec<&RunningInstance> = instances.iter().filter(|i| i.hwnd != 0).collect();
    if humanize && ordered.len() > 1 {
        for i in (1..ordered.len()).rev() {
            let j = (rand_u64() as usize) % (i + 1);
            ordered.swap(i, j);
        }
    }

    for (idx, inst) in ordered.iter().enumerate() {
        let hwnd = inst.hwnd as HWND;
        let is_prev_fg = hwnd == prev_fg;

        // If "only_background" is ON, only skip the focused Roblox window while the user is actively
        // moving/typing (<10s idle). If they are actually idle (>=10s), still jump so they aren't kicked!
        if only_background && is_prev_fg && user_idle_ms < 10_000 {
            report.skipped_active_fg += 1;
            continue;
        }

        if humanize && idx > 0 {
            thread::sleep(Duration::from_millis(rand_range_u64(140, 380)));
        }

        let effective_key = if vary_action {
            pick_varied_afk_key(key)
        } else {
            key
        };
        let (vk1, vk2, extended): (u16, Option<u16>, bool) = match effective_key {
            AntiAfkKey::Space => (VK_SPACE, None, false),
            AntiAfkKey::MoveWS => {
                if humanize && (rand_u64() & 1) == 1 {
                    (VK_S, Some(VK_W), false)
                } else {
                    (VK_W, Some(VK_S), false)
                }
            }
            AntiAfkKey::RotateArrows => {
                if humanize && (rand_u64() & 1) == 1 {
                    (VK_LEFT, Some(VK_RIGHT), true)
                } else {
                    (VK_RIGHT, Some(VK_LEFT), true)
                }
            }
        };

        let settle_ms = if humanize {
            rand_range_u64(140, 235)
        } else {
            160
        };
        let hold1_ms = if humanize {
            rand_range_u64(145, 255)
        } else {
            180
        };
        let hold2_ms = if humanize {
            rand_range_u64(135, 240)
        } else {
            180
        };
        let between_ms = if humanize {
            rand_range_u64(55, 145)
        } else {
            60
        };
        let release_ms = if humanize {
            rand_range_u64(60, 125)
        } else {
            70
        };

        if use_focus {
            unsafe {
                let was_minimized = IsIconic(hwnd) != 0;
                let bumped_prio = if inst.low_priority {
                    set_process_low_priority(inst.pid, false).is_ok()
                } else {
                    false
                };

                let focused = if is_prev_fg && !was_minimized {
                    true
                } else {
                    let ok = force_foreground(hwnd);
                    if ok {
                        // Let Roblox process WM_ACTIVATE / WM_SETFOCUS cleanly before key press
                        thread::sleep(Duration::from_millis(settle_ms));
                    }
                    ok
                };

                if !focused {
                    if bumped_prio {
                        let _ = set_process_low_priority(inst.pid, true);
                    }
                    report.focus_failed += 1;
                    continue;
                }

                // Natural small relative mouse drift + return
                let (dx, dy) = if humanize {
                    let sign_x = if (rand_u64() & 1) == 0 { 1 } else { -1 };
                    let sign_y = if (rand_u64() & 1) == 0 { 1 } else { -1 };
                    (
                        sign_x * rand_range_u64(1, 5) as i32,
                        sign_y * rand_range_u64(0, 3) as i32,
                    )
                } else {
                    (2, 0)
                };
                let mut m1 = INPUT {
                    r#type: INPUT_MOUSE,
                    Anonymous: INPUT_0 {
                        mi: MOUSEINPUT {
                            dx,
                            dy,
                            mouseData: 0,
                            dwFlags: MOUSEEVENTF_MOVE,
                            time: 0,
                            dwExtraInfo: 0,
                        },
                    },
                };
                let mut m2 = INPUT {
                    r#type: INPUT_MOUSE,
                    Anonymous: INPUT_0 {
                        mi: MOUSEINPUT {
                            dx: -dx,
                            dy: -dy,
                            mouseData: 0,
                            dwFlags: MOUSEEVENTF_MOVE,
                            time: 0,
                            dwExtraInfo: 0,
                        },
                    },
                };
                SendInput(1, &mut m1, std::mem::size_of::<INPUT>() as i32);
                if humanize {
                    thread::sleep(Duration::from_millis(rand_range_u64(18, 45)));
                }
                SendInput(1, &mut m2, std::mem::size_of::<INPUT>() as i32);

                send_scancode_key_tap(vk1, extended, hold1_ms);
                if let Some(second) = vk2 {
                    thread::sleep(Duration::from_millis(between_ms));
                    send_scancode_key_tap(second, extended, hold2_ms);
                } else if humanize && rand_range_u64(0, 99) < 18 {
                    // Occasional gentle micro camera twitch alongside a jump so actions feel organic
                    thread::sleep(Duration::from_millis(rand_range_u64(80, 180)));
                    let cam_vk = if (rand_u64() & 1) == 0 {
                        VK_RIGHT
                    } else {
                        VK_LEFT
                    };
                    send_scancode_key_tap(cam_vk, true, rand_range_u64(85, 145));
                }
                thread::sleep(Duration::from_millis(release_ms));

                if was_minimized {
                    ShowWindow(hwnd, SW_MINIMIZE);
                }
                if bumped_prio {
                    let _ = set_process_low_priority(inst.pid, true);
                }
            }
        } else {
            unsafe {
                if is_prev_fg {
                    // Already focused: send genuine hardware scancode so the character jumps reliably
                    send_scancode_key_tap(vk1, extended, hold1_ms);
                    if let Some(second) = vk2 {
                        thread::sleep(Duration::from_millis(between_ms));
                        send_scancode_key_tap(second, extended, hold2_ms);
                    }
                } else {
                    let scan = hardware_scancode(vk1) as isize;
                    let ext_bit: isize = if extended { 1 << 24 } else { 0 };
                    let ldown = (scan << 16) | 1 | ext_bit;
                    let lup = ldown | (1 << 30) | (1 << 31);
                    let mx = if humanize {
                        rand_range_u64(80, 220) as isize
                    } else {
                        120
                    };
                    let my = if humanize {
                        rand_range_u64(80, 220) as isize
                    } else {
                        120
                    };
                    PostMessageW(hwnd, WM_ACTIVATE, 1, 0);
                    PostMessageW(hwnd, WM_SETFOCUS, 0, 0);
                    PostMessageW(hwnd, WM_MOUSEMOVE, 0, (my << 16) | mx);
                    PostMessageW(hwnd, WM_KEYDOWN, vk1 as usize, ldown);
                    thread::sleep(Duration::from_millis(hold1_ms));
                    PostMessageW(hwnd, WM_KEYUP, vk1 as usize, lup);
                }
            }
        }
        report.pulsed += 1;
    }

    if use_focus && !prev_fg.is_null() && report.pulsed > 0 {
        unsafe {
            if GetForegroundWindow() != prev_fg {
                force_foreground(prev_fg);
            }
        }
    }

    report
}

#[cfg(not(windows))]
pub fn send_anti_afk_pulse(
    instances: &[RunningInstance],
    _method: AntiAfkMethod,
    _key: AntiAfkKey,
    _only_background: bool,
    _humanize: bool,
    _vary_action: bool,
) -> AntiAfkPulseReport {
    AntiAfkPulseReport {
        pulsed: instances.len(),
        skipped_active_fg: 0,
        focus_failed: 0,
    }
}

#[cfg(windows)]
pub fn clipboard_get_text() -> Option<String> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::System::DataExchange::{
        CloseClipboard, GetClipboardData, OpenClipboard,
    };
    use windows_sys::Win32::System::Memory::{GlobalLock, GlobalUnlock};

    const CF_UNICODETEXT: u32 = 13;

    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return None;
        }
        let h = GetClipboardData(CF_UNICODETEXT);
        if h.is_null() {
            CloseClipboard();
            return None;
        }
        let ptr = GlobalLock(h as _) as *const u16;
        if ptr.is_null() {
            CloseClipboard();
            return None;
        }
        let mut len = 0usize;
        while *ptr.add(len) != 0 && len < 8192 {
            len += 1;
        }
        let slice = std::slice::from_raw_parts(ptr, len);
        let text = OsString::from_wide(slice).to_string_lossy().to_string();
        GlobalUnlock(h as _);
        CloseClipboard();
        Some(text)
    }
}

#[cfg(not(windows))]
pub fn clipboard_get_text() -> Option<String> {
    None
}

#[cfg(windows)]
pub fn send_own_window_to_bottom() {
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowThreadProcessId, SetWindowPos, HWND_BOTTOM, SWP_NOACTIVATE,
        SWP_NOMOVE, SWP_NOSIZE,
    };

    unsafe extern "system" fn enum_own(hwnd: HWND, lparam: LPARAM) -> i32 {
        let target_pid = lparam as u32;
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == target_pid {
            SetWindowPos(
                hwnd,
                HWND_BOTTOM,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
        1
    }

    unsafe {
        let my_pid = GetCurrentProcessId();
        EnumWindows(Some(enum_own), my_pid as LPARAM);
    }
}

#[cfg(not(windows))]
pub fn send_own_window_to_bottom() {}

#[cfg(windows)]
pub fn set_windows_startup(enabled: bool, minimized: bool) -> Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    const HKEY_CURRENT_USER: isize = -2147483647isize; // 0x80000001
    const KEY_SET_VALUE: u32 = 0x0002;
    const REG_SZ: u32 = 1;

    #[link(name = "advapi32")]
    extern "system" {
        fn RegOpenKeyExW(
            hkey: isize,
            subkey: *const u16,
            options: u32,
            sam: u32,
            result: *mut isize,
        ) -> i32;
        fn RegSetValueExW(
            hkey: isize,
            value_name: *const u16,
            reserved: u32,
            val_type: u32,
            data: *const u8,
            cb_data: u32,
        ) -> i32;
        fn RegDeleteValueW(hkey: isize, value_name: *const u16) -> i32;
        fn RegCloseKey(hkey: isize) -> i32;
    }

    let subkey: Vec<u16> = OsStr::new(r"Software\Microsoft\Windows\CurrentVersion\Run")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let val_name: Vec<u16> = OsStr::new("RbxMultiManager")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let mut hkey: isize = 0;
        let rc = RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_SET_VALUE, &mut hkey);
        if rc != 0 {
            return Err(format!("Não foi possível abrir o Registro de inicialização (código {}).", rc));
        }
        let res = if enabled {
            let exe = std::env::current_exe()
                .map_err(|e| format!("Erro ao obter caminho do executável: {}", e))?;
            let cmd = if minimized {
                format!("\"{}\" --minimized", exe.display())
            } else {
                format!("\"{}\"", exe.display())
            };
            let wide: Vec<u16> = OsStr::new(&cmd)
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();
            let rc2 = RegSetValueExW(
                hkey,
                val_name.as_ptr(),
                0,
                REG_SZ,
                wide.as_ptr() as *const u8,
                (wide.len() * 2) as u32,
            );
            if rc2 == 0 {
                Ok(())
            } else {
                Err(format!("Falha ao gravar inicialização no Registro (código {}).", rc2))
            }
        } else {
            let _ = RegDeleteValueW(hkey, val_name.as_ptr());
            Ok(())
        };
        RegCloseKey(hkey);
        res
    }
}

#[cfg(not(windows))]
pub fn set_windows_startup(_enabled: bool, _minimized: bool) -> Result<(), String> {
    Ok(())
}

#[cfg(windows)]
pub fn find_own_main_hwnd() -> isize {
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextW, GetWindowThreadProcessId,
    };

    struct FindData {
        pid: u32,
        found: isize,
    }

    unsafe extern "system" fn cb(hwnd: HWND, lparam: LPARAM) -> i32 {
        let data = &mut *(lparam as *mut FindData);
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == data.pid {
            let mut buf = [0u16; 128];
            let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
            if len > 0 {
                let title = String::from_utf16_lossy(&buf[..len as usize]);
                if title.contains("RbxMulti") {
                    data.found = hwnd as isize;
                    return 0;
                }
            }
        }
        1
    }

    unsafe {
        let mut data = FindData {
            pid: GetCurrentProcessId(),
            found: 0,
        };
        EnumWindows(Some(cb), &mut data as *mut FindData as LPARAM);
        data.found
    }
}

#[cfg(windows)]
pub fn hide_own_window_to_tray() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
    let hwnd = find_own_main_hwnd();
    if hwnd != 0 {
        unsafe {
            ShowWindow(hwnd as _, SW_HIDE);
        }
    }
}

#[cfg(windows)]
pub fn show_own_window_from_tray() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
    };
    let hwnd = find_own_main_hwnd();
    if hwnd != 0 {
        unsafe {
            ShowWindow(hwnd as _, SW_SHOW);
            ShowWindow(hwnd as _, SW_RESTORE);
            SetForegroundWindow(hwnd as _);
        }
        macroquad::window::miniquad::window::schedule_update();
    }
}

#[cfg(not(windows))]
pub fn hide_own_window_to_tray() {}

#[cfg(not(windows))]
pub fn show_own_window_from_tray() {}

#[cfg(windows)]
pub struct SystemTrayHandle {
    tray_hwnd: std::sync::Arc<std::sync::atomic::AtomicIsize>,
}

#[cfg(windows)]
impl SystemTrayHandle {
    pub fn start() -> Self {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use std::ptr;
        use std::sync::atomic::{AtomicIsize, Ordering};
        use std::sync::Arc;
        use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
            DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW, LoadIconW,
            PostQuitMessage, RegisterClassW, SetForegroundWindow, TrackPopupMenu,
            TranslateMessage, IDI_APPLICATION, MF_STRING, MSG, TPM_BOTTOMALIGN, TPM_LEFTALIGN,
            TPM_RETURNCMD, WM_DESTROY, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_RBUTTONUP, WM_USER,
            WNDCLASSW,
        };

        const WM_TRAYICON: u32 = WM_USER + 42;
        const NIF_MESSAGE: u32 = 0x00000001;
        const NIF_ICON: u32 = 0x00000002;
        const NIF_TIP: u32 = 0x00000004;
        const NIM_ADD: u32 = 0x00000000;
        const NIM_DELETE: u32 = 0x00000002;
        const IDM_OPEN: u32 = 1001;
        const IDM_EXIT: u32 = 1002;

        #[repr(C)]
        struct NotifyIconDataW {
            cb_size: u32,
            hwnd: HWND,
            u_id: u32,
            u_flags: u32,
            u_callback_message: u32,
            h_icon: isize,
            sz_tip: [u16; 128],
            dw_state: u32,
            dw_state_mask: u32,
            sz_info: [u16; 256],
            u_timeout_or_version: u32,
            sz_info_title: [u16; 64],
            dw_info_flags: u32,
            guid_item: [u8; 16],
            h_balloon_icon: isize,
        }

        #[link(name = "shell32")]
        extern "system" {
            fn Shell_NotifyIconW(dw_message: u32, lp_data: *mut NotifyIconDataW) -> i32;
            fn ExtractIconW(h_inst: isize, lpsz_exe_file_name: *const u16, n_icon_index: u32) -> isize;
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn GetModuleHandleW(lp_module_name: *const u16) -> isize;
        }

        unsafe extern "system" fn tray_wnd_proc(
            hwnd: HWND,
            msg: u32,
            wparam: WPARAM,
            lparam: LPARAM,
        ) -> LRESULT {
            if msg == WM_TRAYICON {
                let ev = (lparam as u32) & 0xFFFF;
                if ev == WM_LBUTTONUP || ev == WM_LBUTTONDBLCLK {
                    show_own_window_from_tray();
                    return 0;
                }
                if ev == WM_RBUTTONUP {
                    let hmenu = CreatePopupMenu();
                    if !hmenu.is_null() {
                        let open_lbl: Vec<u16> = OsStr::new("Abrir RbxMulti Manager")
                            .encode_wide()
                            .chain(std::iter::once(0))
                            .collect();
                        let exit_lbl: Vec<u16> = OsStr::new("Sair")
                            .encode_wide()
                            .chain(std::iter::once(0))
                            .collect();
                        AppendMenuW(hmenu, MF_STRING, IDM_OPEN as usize, open_lbl.as_ptr());
                        AppendMenuW(hmenu, MF_STRING, IDM_EXIT as usize, exit_lbl.as_ptr());
                        let mut pt = POINT { x: 0, y: 0 };
                        GetCursorPos(&mut pt);
                        SetForegroundWindow(hwnd);
                        let cmd = TrackPopupMenu(
                            hmenu,
                            TPM_RETURNCMD | TPM_LEFTALIGN | TPM_BOTTOMALIGN,
                            pt.x,
                            pt.y,
                            0,
                            hwnd,
                            ptr::null(),
                        ) as u32;
                        DestroyMenu(hmenu);
                        if cmd == IDM_OPEN {
                            show_own_window_from_tray();
                        } else if cmd == IDM_EXIT {
                            let mut nid: NotifyIconDataW = std::mem::zeroed();
                            nid.cb_size = std::mem::size_of::<NotifyIconDataW>() as u32;
                            nid.hwnd = hwnd;
                            nid.u_id = 1;
                            Shell_NotifyIconW(NIM_DELETE, &mut nid);
                            std::process::exit(0);
                        }
                    }
                    return 0;
                }
            } else if msg == WM_DESTROY {
                let mut nid: NotifyIconDataW = std::mem::zeroed();
                nid.cb_size = std::mem::size_of::<NotifyIconDataW>() as u32;
                nid.hwnd = hwnd;
                nid.u_id = 1;
                Shell_NotifyIconW(NIM_DELETE, &mut nid);
                PostQuitMessage(0);
                return 0;
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }

        let tray_hwnd = Arc::new(AtomicIsize::new(0));
        let tray_hwnd_clone = Arc::clone(&tray_hwnd);

        std::thread::Builder::new()
            .name("rbx-system-tray".to_string())
            .spawn(move || unsafe {
                let hinst = GetModuleHandleW(ptr::null());
                let cls_name: Vec<u16> = OsStr::new("RbxMultiTrayWindowClass")
                    .encode_wide()
                    .chain(std::iter::once(0))
                    .collect();
                let wc = WNDCLASSW {
                    style: 0,
                    lpfnWndProc: Some(tray_wnd_proc),
                    cbClsExtra: 0,
                    cbWndExtra: 0,
                    hInstance: hinst as _,
                    hIcon: ptr::null_mut(),
                    hCursor: ptr::null_mut(),
                    hbrBackground: ptr::null_mut(),
                    lpszMenuName: ptr::null(),
                    lpszClassName: cls_name.as_ptr(),
                };
                RegisterClassW(&wc);
                let hwnd = CreateWindowExW(
                    0,
                    cls_name.as_ptr(),
                    cls_name.as_ptr(),
                    0,
                    0,
                    0,
                    0,
                    0,
                    ptr::null_mut(),
                    ptr::null_mut(),
                    hinst as _,
                    ptr::null(),
                );
                if hwnd.is_null() {
                    return;
                }
                tray_hwnd_clone.store(hwnd as isize, Ordering::Relaxed);

                let exe_icon = std::env::current_exe()
                    .ok()
                    .map(|p| {
                        let w: Vec<u16> = p.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
                        ExtractIconW(hinst, w.as_ptr(), 0)
                    })
                    .filter(|&h| h != 0 && h != 1)
                    .unwrap_or_else(|| LoadIconW(ptr::null_mut(), IDI_APPLICATION) as isize);

                let mut nid: NotifyIconDataW = std::mem::zeroed();
                nid.cb_size = std::mem::size_of::<NotifyIconDataW>() as u32;
                nid.hwnd = hwnd;
                nid.u_id = 1;
                nid.u_flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
                nid.u_callback_message = WM_TRAYICON;
                nid.h_icon = exe_icon;
                for (i, ch) in "RbxMulti Manager".encode_utf16().take(127).enumerate() {
                    nid.sz_tip[i] = ch;
                }
                Shell_NotifyIconW(NIM_ADD, &mut nid);

                let mut msg: MSG = std::mem::zeroed();
                while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                let _ = DestroyWindow(hwnd);
            })
            .ok();

        Self { tray_hwnd }
    }
}

#[cfg(windows)]
impl Drop for SystemTrayHandle {
    fn drop(&mut self) {
        use std::sync::atomic::Ordering;
        use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};
        let h = self.tray_hwnd.load(Ordering::Relaxed);
        if h != 0 {
            unsafe {
                PostMessageW(h as _, WM_CLOSE, 0, 0);
            }
        }
    }
}

#[cfg(not(windows))]
pub struct SystemTrayHandle;

#[cfg(not(windows))]
impl SystemTrayHandle {
    pub fn start() -> Self {
        Self
    }
}
