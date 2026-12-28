use crate::models::{Account, CameraMode, FpsSettings, RendererMode, RobloxInstall, RobloxSettings};
use serde_json::{Map, Value};
use std::fs;
use std::path::PathBuf;

pub fn global_basic_settings_path() -> Option<PathBuf> {
    std::env::var("LOCALAPPDATA")
        .ok()
        .map(|p| PathBuf::from(p).join("Roblox").join("GlobalBasicSettings_13.xml"))
}

pub fn app_storage_path() -> Option<PathBuf> {
    std::env::var("LOCALAPPDATA").ok().map(|p| {
        PathBuf::from(p)
            .join("Roblox")
            .join("LocalStorage")
            .join("appStorage.json")
    })
}

/// Reads the last authenticated Roblox `UserId` from `appStorage.json` (used to auto-link
/// an already-open Roblox window back to its saved account after restarting RbxMulti).
pub fn read_last_logged_in_user_id() -> Option<u64> {
    let path = app_storage_path()?;
    let text = fs::read_to_string(&path).ok()?;
    let val: Value = serde_json::from_str(&text).ok()?;
    let obj = val.as_object()?;
    let uid_val = obj.get("UserId")?;
    if let Some(s) = uid_val.as_str() {
        s.trim().parse::<u64>().ok().filter(|&id| id > 0)
    } else {
        uid_val.as_u64().filter(|&id| id > 0)
    }
}

/// Patches Roblox Desktop App `LocalStorage\appStorage.json` (`AuthenticatedTheme` and per-user
/// `DeviceLevelTheme`) so the Roblox start/home menu always opens in Dark Mode (or Light Mode)
/// without disturbing any other keys in `appStorage.json`.
pub fn patch_app_storage_dark_mode_json(
    existing: Option<&str>,
    user_id: Option<u64>,
    dark_mode: bool,
    all_user_ids: &[u64],
) -> String {
    let mut root: Map<String, Value> = existing
        .and_then(|s| serde_json::from_str::<Value>(s).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();

    let theme_str = if dark_mode { "dark" } else { "light" };
    root.insert("AuthenticatedTheme".to_string(), Value::from(theme_str));
    root.insert("Theme".to_string(), Value::from(theme_str));

    let mut device_themes: Map<String, Value> = root
        .get("DeviceLevelTheme")
        .and_then(|v| v.as_str())
        .and_then(|s| serde_json::from_str::<Value>(s).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();

    if let Some(uid) = user_id {
        if uid > 0 {
            device_themes.insert(uid.to_string(), Value::from(theme_str));
        }
    } else {
        let existing_keys: Vec<String> = device_themes.keys().cloned().collect();
        for k in existing_keys {
            device_themes.insert(k, Value::from(theme_str));
        }
        for &uid in all_user_ids {
            if uid > 0 {
                device_themes.insert(uid.to_string(), Value::from(theme_str));
            }
        }
    }

    if !device_themes.is_empty() {
        if let Ok(encoded) = serde_json::to_string(&Value::Object(device_themes)) {
            root.insert("DeviceLevelTheme".to_string(), Value::from(encoded));
        }
    }

    // Refresh snapshot timestamp so Roblox Desktop App treats the local theme as up-to-date
    let now_unix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    if now_unix > 0 {
        root.insert(
            "DeviceLevelThemeSnapshotTimestamp".to_string(),
            Value::from(now_unix.to_string()),
        );
    }

    serde_json::to_string(&Value::Object(root)).unwrap_or_else(|_| "{}".to_string())
}

pub fn apply_roblox_dark_mode(
    user_id: Option<u64>,
    dark_mode: bool,
    all_user_ids: &[u64],
) -> Result<(), String> {
    let Some(path) = app_storage_path() else {
        return Ok(());
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let existing = fs::read_to_string(&path).ok();
    let patched = patch_app_storage_dark_mode_json(existing.as_deref(), user_id, dark_mode, all_user_ids);
    fs::write(&path, patched).map_err(|e| format!("Falha ao gravar appStorage.json: {}", e))
}

pub fn client_app_settings_path(installs: &[RobloxInstall]) -> Option<PathBuf> {
    if let Some(latest) = installs.first() {
        return Some(
            PathBuf::from(&latest.dir_path)
                .join("ClientSettings")
                .join("ClientAppSettings.json"),
        );
    }
    std::env::var("LOCALAPPDATA").ok().map(|p| {
        PathBuf::from(p)
            .join("Roblox")
            .join("ClientSettings")
            .join("ClientAppSettings.json")
    })
}

pub fn build_fastflags_map(
    existing_json: Option<&str>,
    roblox_cfg: &RobloxSettings,
    fps_cfg: &FpsSettings,
) -> Value {
    build_fastflags_map_ex(existing_json, roblox_cfg, fps_cfg, false)
}

pub fn build_fastflags_map_ex(
    existing_json: Option<&str>,
    roblox_cfg: &RobloxSettings,
    fps_cfg: &FpsSettings,
    ultra_eco: bool,
) -> Value {
    let mut map: Map<String, Value> = existing_json
        .and_then(|s| serde_json::from_str::<Value>(s).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();

    // FPS Limiter FastFlags
    if fps_cfg.enabled {
        map.insert(
            "DFIntTaskSchedulerTargetFps".to_string(),
            Value::from(fps_cfg.target_fps as i64),
        );
        if fps_cfg.target_fps > 240 || fps_cfg.unlock_above_240 {
            map.insert(
                "FFlagTaskSchedulerLimitTargetFpsTo2402".to_string(),
                Value::Bool(false),
            );
        } else {
            map.remove("FFlagTaskSchedulerLimitTargetFpsTo2402");
        }
    } else {
        map.remove("DFIntTaskSchedulerTargetFps");
        map.remove("FFlagTaskSchedulerLimitTargetFpsTo2402");
    }

    // Renderer selection
    for key in [
        "FFlagDebugGraphicsPreferD3D11",
        "FFlagDebugGraphicsPreferVulkan",
        "FFlagDebugGraphicsPreferOpenGL",
    ] {
        map.remove(key);
    }
    match roblox_cfg.renderer {
        RendererMode::Auto => {}
        RendererMode::D3D11 => {
            map.insert(
                "FFlagDebugGraphicsPreferD3D11".to_string(),
                Value::Bool(true),
            );
        }
        RendererMode::Vulkan => {
            map.insert(
                "FFlagDebugGraphicsPreferVulkan".to_string(),
                Value::Bool(true),
            );
        }
        RendererMode::OpenGL => {
            map.insert(
                "FFlagDebugGraphicsPreferOpenGL".to_string(),
                Value::Bool(true),
            );
        }
    }

    // Shadows
    if roblox_cfg.disable_shadows || ultra_eco {
        map.insert("FIntRenderShadowIntensity".to_string(), Value::from(0));
    } else {
        map.remove("FIntRenderShadowIntensity");
    }

    // Low textures / Potato mode
    if roblox_cfg.low_textures || ultra_eco {
        map.insert("DFIntTextureQualityOverride".to_string(), Value::from(0));
        map.insert(
            "DFFlagTextureQualityOverrideEnabled".to_string(),
            Value::Bool(true),
        );
    } else {
        map.remove("DFIntTextureQualityOverride");
        map.remove("DFFlagTextureQualityOverrideEnabled");
    }

    // Post FX
    if roblox_cfg.disable_post_fx || ultra_eco {
        map.insert("FFlagDisablePostFx".to_string(), Value::Bool(true));
    } else {
        map.remove("FFlagDisablePostFx");
    }

    // Ultra-Low GPU / Eco AFK FastFlags (no AA, no grass, lightest Voxel lighting, min FRM, no DPI scale)
    if ultra_eco {
        map.insert("FIntDebugForceMSAASamples".to_string(), Value::from(0));
        map.insert("DFFlagDisableDPIScale".to_string(), Value::Bool(true));
        map.insert(
            "DFFlagDebugRenderForceTechnologyVoxel".to_string(),
            Value::Bool(true),
        );
        map.insert(
            "DFIntDebugFRMQualityLevelOverride".to_string(),
            Value::from(1),
        );
        map.insert("FIntFRMMinGrassDistance".to_string(), Value::from(0));
        map.insert("FIntFRMMaxGrassDistance".to_string(), Value::from(0));
    } else {
        for key in [
            "FIntDebugForceMSAASamples",
            "DFFlagDisableDPIScale",
            "DFFlagDebugRenderForceTechnologyVoxel",
            "DFIntDebugFRMQualityLevelOverride",
            "FIntFRMMinGrassDistance",
            "FIntFRMMaxGrassDistance",
        ] {
            map.remove(key);
        }
    }

    // Telemetry
    if roblox_cfg.disable_telemetry || ultra_eco {
        map.insert(
            "FFlagDebugDisableTelemetryEphemeralCounter".to_string(),
            Value::Bool(true),
        );
        map.insert(
            "FFlagDebugDisableTelemetryEphemeralStat".to_string(),
            Value::Bool(true),
        );
    } else {
        map.remove("FFlagDebugDisableTelemetryEphemeralCounter");
        map.remove("FFlagDebugDisableTelemetryEphemeralStat");
    }

    Value::Object(map)
}

/// Resolves the effective RobloxSettings, FpsSettings, ultra_eco GPU flag, and whether this account
/// overrides the global settings at launch time.
pub fn resolve_account_settings(
    acc: &Account,
    global_rbx: &RobloxSettings,
    global_fps: &FpsSettings,
) -> (RobloxSettings, FpsSettings, bool, bool) {
    let p = &acc.profile;
    let has_override = p.use_custom
        || p.eco_mode
        || p.override_graphics
        || p.override_volume
        || p.mute_audio
        || p.override_sensitivity
        || p.disable_telemetry
        || p.override_extras
        || acc.custom_fps.is_some()
        || p.resolution != crate::models::ResolutionPreset::Default
        || p.dark_mode;
    if !has_override {
        return (global_rbx.clone(), global_fps.clone(), false, false);
    }

    let mut rbx = global_rbx.clone();
    let mut fps = global_fps.clone();
    let ultra_eco = p.eco_mode || p.low_gpu_mode;

    if let Some(target) = acc.custom_fps {
        fps.enabled = true;
        fps.target_fps = target.clamp(5, 999);
    } else if p.eco_mode {
        fps.enabled = true;
        fps.target_fps = 24;
    }

    let eff_res = p.effective_resolution(global_rbx.resolution);
    rbx.resolution = eff_res;
    if eff_res != crate::models::ResolutionPreset::Default {
        rbx.fullscreen = false;
    }

    if p.use_custom || p.eco_mode {
        rbx.auto_quality = p.auto_quality && !p.eco_mode;
        rbx.graphics_quality = p.graphics_quality.clamp(1, 10);
        rbx.renderer = p.renderer;
        rbx.disable_shadows = p.disable_shadows || p.eco_mode || p.low_gpu_mode;
        rbx.low_textures = p.low_textures || p.eco_mode || p.low_gpu_mode;
        rbx.disable_post_fx = p.disable_post_fx || p.eco_mode || p.low_gpu_mode;
        rbx.disable_telemetry = p.disable_telemetry || p.eco_mode || global_rbx.disable_telemetry;
        rbx.dark_mode = p.dark_mode || p.eco_mode || global_rbx.dark_mode;
        if p.override_extras {
            rbx.camera_mode = p.camera_mode;
            rbx.shift_lock = p.shift_lock;
            rbx.performance_stats = p.performance_stats;
            if eff_res == crate::models::ResolutionPreset::Default && !p.eco_mode {
                rbx.fullscreen = p.fullscreen;
            }
        }
        if p.eco_mode {
            rbx.disable_telemetry = true;
            rbx.fullscreen = false;
        }
        if p.low_cpu_mode || p.eco_mode {
            fps.low_cpu_background = true;
        }
    } else if p.dark_mode || global_rbx.dark_mode {
        rbx.dark_mode = true;
    }

    if p.mute_audio || p.eco_mode {
        rbx.master_volume = 0.0;
    } else if p.override_volume {
        rbx.master_volume = p.master_volume.clamp(0.0, 1.0);
    }

    if p.override_sensitivity {
        rbx.mouse_sensitivity = p.mouse_sensitivity.clamp(0.1, 4.0);
    }

    (rbx, fps, ultra_eco, true)
}

#[derive(Debug, Clone, Default)]
pub struct LiveGameXmlSettings {
    pub graphics_quality: Option<u8>,
    pub auto_quality: Option<bool>,
    pub master_volume: Option<f32>,
    pub mouse_sensitivity: Option<f32>,
    pub fullscreen: Option<bool>,
    pub shift_lock: Option<bool>,
    pub performance_stats: Option<bool>,
    pub camera_mode: Option<CameraMode>,
    pub modified_epoch_secs: u64,
}

/// Reads the live in-game settings from Roblox's GlobalBasicSettings_13.xml without modifying it.
pub fn read_live_game_xml_settings() -> Option<LiveGameXmlSettings> {
    let xml_path = global_basic_settings_path()?;
    let meta = fs::metadata(&xml_path).ok()?;
    let modified_epoch_secs = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let xml = fs::read_to_string(&xml_path).ok()?;

    let mut out = LiveGameXmlSettings {
        modified_epoch_secs,
        ..Default::default()
    };

    if let Some(q) = read_xml_tag(&xml, "token", "SavedQualityLevel")
        .and_then(|v| v.parse::<u8>().ok())
    {
        if q == 0 {
            out.auto_quality = Some(true);
            if let Some(gq) = read_xml_tag(&xml, "int", "GraphicsQualityLevel")
                .and_then(|v| v.parse::<u8>().ok())
            {
                if (1..=10).contains(&gq) {
                    out.graphics_quality = Some(gq);
                }
            }
        } else {
            out.auto_quality = Some(false);
            out.graphics_quality = Some(q.clamp(1, 10));
        }
    }
    if let Some(vol) = read_xml_tag(&xml, "float", "MasterVolume")
        .and_then(|v| v.parse::<f32>().ok())
    {
        out.master_volume = Some(vol.clamp(0.0, 1.0));
    }
    // Prefer MouseSensitivityFirstPerson X (modern Roblox), fallback to MouseSensitivity float
    let sens_fp = read_xml_vector2(&xml, "MouseSensitivityFirstPerson")
        .and_then(|(x, _)| x.parse::<f32>().ok());
    let sens_scalar = read_xml_tag(&xml, "float", "MouseSensitivity")
        .and_then(|v| v.parse::<f32>().ok());
    if let Some(s) = sens_fp.or(sens_scalar) {
        out.mouse_sensitivity = Some(s.clamp(0.1, 4.0));
    }
    if let Some(fs_val) = read_xml_tag(&xml, "bool", "Fullscreen") {
        out.fullscreen = Some(fs_val == "true");
    }
    if let Some(sl) = read_xml_tag(&xml, "token", "ControlMode") {
        out.shift_lock = Some(sl != "0");
    }
    if let Some(ps) = read_xml_tag(&xml, "bool", "PerformanceStatsVisible") {
        out.performance_stats = Some(ps == "true");
    }
    if let Some(cm) = read_xml_tag(&xml, "token", "ComputerCameraMovementMode")
        .and_then(|v| v.parse::<u32>().ok())
    {
        out.camera_mode = Some(CameraMode::from_xml_token(cm));
    }

    Some(out)
}

#[derive(Debug, Clone, Default)]
pub struct LaunchDiskBackup {
    pub saved_quality_level: Option<String>,
    pub graphics_quality_level: Option<String>,
    pub master_volume: Option<String>,
    pub mouse_sensitivity: Option<String>,
    pub sens_fp: Option<(String, String)>,
    pub sens_tp: Option<(String, String)>,
    pub framerate_cap: Option<String>,
    pub fullscreen: Option<String>,
    pub control_mode: Option<String>,
    pub perf_stats: Option<String>,
    pub camera_mode: Option<String>,
    pub ff_before: Option<String>,
}

pub fn capture_launch_disk_backup(installs: &[RobloxInstall]) -> LaunchDiskBackup {
    let xml_before = global_basic_settings_path().and_then(|p| fs::read_to_string(p).ok());
    let ff_before = client_app_settings_path(installs).and_then(|p| fs::read_to_string(p).ok());
    LaunchDiskBackup {
        saved_quality_level: xml_before
            .as_deref()
            .and_then(|x| read_xml_tag(x, "token", "SavedQualityLevel")),
        graphics_quality_level: xml_before
            .as_deref()
            .and_then(|x| read_xml_tag(x, "int", "GraphicsQualityLevel")),
        master_volume: xml_before
            .as_deref()
            .and_then(|x| read_xml_tag(x, "float", "MasterVolume")),
        mouse_sensitivity: xml_before
            .as_deref()
            .and_then(|x| read_xml_tag(x, "float", "MouseSensitivity")),
        sens_fp: xml_before
            .as_deref()
            .and_then(|x| read_xml_vector2(x, "MouseSensitivityFirstPerson")),
        sens_tp: xml_before
            .as_deref()
            .and_then(|x| read_xml_vector2(x, "MouseSensitivityThirdPerson")),
        framerate_cap: xml_before
            .as_deref()
            .and_then(|x| read_xml_tag(x, "int", "FramerateCap")),
        fullscreen: xml_before
            .as_deref()
            .and_then(|x| read_xml_tag(x, "bool", "Fullscreen")),
        control_mode: xml_before
            .as_deref()
            .and_then(|x| read_xml_tag(x, "token", "ControlMode")),
        perf_stats: xml_before
            .as_deref()
            .and_then(|x| read_xml_tag(x, "bool", "PerformanceStatsVisible")),
        camera_mode: xml_before
            .as_deref()
            .and_then(|x| read_xml_tag(x, "token", "ComputerCameraMovementMode")),
        ff_before,
    }
}

/// Selectively restores ONLY the exact XML tags and ClientAppSettings.json that were temporarily
/// modified for a custom/Eco launch, reading the latest on-disk XML so in-game Sound, Graphics,
/// Sensitivity, and other Roblox settings are NEVER wiped, and NEVER touching appStorage.json!
pub fn restore_launch_disk_backup(
    installs: &[RobloxInstall],
    backup: &LaunchDiskBackup,
    restore_graphics: bool,
    restore_volume: bool,
    restore_sensitivity: bool,
    restore_fps: bool,
    restore_ff: bool,
) {
    if restore_graphics || restore_volume || restore_sensitivity || restore_fps {
        if let Some(xml_path) = global_basic_settings_path() {
            if let Ok(mut xml) = fs::read_to_string(&xml_path) {
                let mut changed = false;
                if restore_graphics {
                    if let Some(ref v) = backup.saved_quality_level {
                        xml = replace_xml_tag(&xml, "token", "SavedQualityLevel", v);
                        changed = true;
                    }
                    if let Some(ref v) = backup.graphics_quality_level {
                        xml = replace_xml_tag(&xml, "int", "GraphicsQualityLevel", v);
                        changed = true;
                    }
                }
                if restore_volume {
                    if let Some(ref v) = backup.master_volume {
                        xml = replace_xml_tag(&xml, "float", "MasterVolume", v);
                        changed = true;
                    }
                }
                if restore_sensitivity {
                    if let Some(ref v) = backup.mouse_sensitivity {
                        xml = replace_xml_tag(&xml, "float", "MouseSensitivity", v);
                        changed = true;
                    }
                    if let Some((ref vx, ref vy)) = backup.sens_fp {
                        xml = replace_xml_vector2(&xml, "MouseSensitivityFirstPerson", vx, vy);
                        changed = true;
                    }
                    if let Some((ref vx, ref vy)) = backup.sens_tp {
                        xml = replace_xml_vector2(&xml, "MouseSensitivityThirdPerson", vx, vy);
                        changed = true;
                    }
                }
                if restore_fps {
                    if let Some(ref v) = backup.framerate_cap {
                        xml = replace_xml_tag(&xml, "int", "FramerateCap", v);
                        changed = true;
                    }
                }
                if changed {
                    let _ = fs::write(xml_path, xml);
                }
            }
        }
    }
    if restore_ff {
        if let Some(ff_path) = client_app_settings_path(installs) {
            match &backup.ff_before {
                Some(content) => {
                    let _ = fs::write(ff_path, content);
                }
                None => {
                    let _ = fs::remove_file(ff_path);
                }
            }
        }
    }
}

/// Pure helper used both at launch and in self-tests: patches ONLY explicitly requested XML tags.
pub fn patch_xml_selective(
    existing_xml: Option<&str>,
    roblox_cfg: &RobloxSettings,
    fps_cfg: &FpsSettings,
    override_graphics: bool,
    override_volume: bool,
    override_sensitivity: bool,
    override_fps: bool,
) -> String {
    let mut xml = match existing_xml {
        Some(s) if s.contains("<Properties>") => s.to_string(),
        _ => patch_global_basic_settings_xml(None, roblox_cfg, Some(fps_cfg)),
    };
    if override_graphics {
        let q = roblox_cfg.graphics_quality.clamp(1, 10);
        let q_tok = if roblox_cfg.auto_quality { 0 } else { q };
        xml = replace_xml_tag(&xml, "token", "SavedQualityLevel", &q_tok.to_string());
        xml = replace_xml_tag(&xml, "int", "GraphicsQualityLevel", &q.to_string());
    }
    if override_volume {
        let v = format!("{:.2}", roblox_cfg.master_volume.clamp(0.0, 1.0));
        xml = replace_xml_tag(&xml, "float", "MasterVolume", &v);
    }
    if override_sensitivity {
        let s = format!("{:.2}", roblox_cfg.mouse_sensitivity.clamp(0.1, 4.0));
        xml = replace_xml_tag(&xml, "float", "MouseSensitivity", &s);
        xml = replace_xml_vector2(&xml, "MouseSensitivityFirstPerson", &s, &s);
        xml = replace_xml_vector2(&xml, "MouseSensitivityThirdPerson", &s, &s);
    }
    if override_fps && fps_cfg.enabled {
        let cap = if fps_cfg.target_fps >= 999 {
            240
        } else {
            fps_cfg.target_fps.clamp(5, 240)
        };
        xml = replace_xml_tag(&xml, "int", "FramerateCap", &cap.to_string());
    }
    xml
}

pub fn apply_account_launch_extras(roblox_cfg: &RobloxSettings) {
    if let Some(xml_path) = global_basic_settings_path() {
        if let Ok(mut xml) = fs::read_to_string(&xml_path) {
            if xml.contains("<Properties>") {
                xml = replace_xml_tag(
                    &xml,
                    "bool",
                    "Fullscreen",
                    if roblox_cfg.fullscreen { "true" } else { "false" },
                );
                xml = replace_xml_tag(
                    &xml,
                    "token",
                    "ControlMode",
                    if roblox_cfg.shift_lock { "1" } else { "0" },
                );
                xml = replace_xml_tag(
                    &xml,
                    "bool",
                    "PerformanceStatsVisible",
                    if roblox_cfg.performance_stats {
                        "true"
                    } else {
                        "false"
                    },
                );
                xml = replace_xml_tag(
                    &xml,
                    "token",
                    "ComputerCameraMovementMode",
                    &roblox_cfg.camera_mode.xml_token().to_string(),
                );
                let _ = fs::write(xml_path, xml);
            }
        }
    }
}

pub fn restore_launch_extras_backup(backup: &LaunchDiskBackup) {
    if let Some(xml_path) = global_basic_settings_path() {
        if let Ok(mut xml) = fs::read_to_string(&xml_path) {
            let mut changed = false;
            if let Some(ref v) = backup.fullscreen {
                xml = replace_xml_tag(&xml, "bool", "Fullscreen", v);
                changed = true;
            }
            if let Some(ref v) = backup.control_mode {
                xml = replace_xml_tag(&xml, "token", "ControlMode", v);
                changed = true;
            }
            if let Some(ref v) = backup.perf_stats {
                xml = replace_xml_tag(&xml, "bool", "PerformanceStatsVisible", v);
                changed = true;
            }
            if let Some(ref v) = backup.camera_mode {
                xml = replace_xml_tag(&xml, "token", "ComputerCameraMovementMode", v);
                changed = true;
            }
            if changed {
                let _ = fs::write(xml_path, xml);
            }
        }
    }
}

/// Selectively applies ONLY the settings explicitly overridden for this account at launch time,
/// so the user's in-game sound volume, sensitivity & graphics in GlobalBasicSettings_13.xml are NEVER wiped!
pub fn apply_account_launch_config_selective(
    installs: &[RobloxInstall],
    roblox_cfg: &RobloxSettings,
    fps_cfg: &FpsSettings,
    ultra_eco: bool,
    override_fastflags: bool,
    override_graphics: bool,
    override_volume: bool,
    override_sensitivity: bool,
    override_fps: bool,
) -> Result<(), String> {
    if override_fastflags || override_fps || ultra_eco {
        if let Some(ff_path) = client_app_settings_path(installs) {
            if let Some(parent) = ff_path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let existing = fs::read_to_string(&ff_path).ok();
            let merged = build_fastflags_map_ex(existing.as_deref(), roblox_cfg, fps_cfg, ultra_eco);
            if let Ok(pretty) = serde_json::to_string_pretty(&merged) {
                let _ = fs::write(&ff_path, pretty);
            }
        }
    }

    // ONLY touch GlobalBasicSettings_13.xml for the exact fields explicitly overridden!
    if override_graphics || override_volume || override_sensitivity || override_fps {
        if let Some(xml_path) = global_basic_settings_path() {
            if let Some(parent) = xml_path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let existing_xml = fs::read_to_string(&xml_path).ok();
            let xml = patch_xml_selective(
                existing_xml.as_deref(),
                roblox_cfg,
                fps_cfg,
                override_graphics,
                override_volume,
                override_sensitivity,
                override_fps,
            );
            let _ = fs::write(&xml_path, xml);
        }
    }

    Ok(())
}

fn replace_xml_tag(xml: &str, tag: &str, name_attr: &str, new_val: &str) -> String {
    let open = format!("<{} name=\"{}\">", tag, name_attr);
    let close = format!("</{}>", tag);
    if let Some(start) = xml.find(&open) {
        let after_open = start + open.len();
        if let Some(rel_end) = xml[after_open..].find(&close) {
            let end = after_open + rel_end;
            let mut out = String::with_capacity(xml.len() + 32);
            out.push_str(&xml[..after_open]);
            out.push_str(new_val);
            out.push_str(&xml[end..]);
            return out;
        }
    }
    // If tag missing, insert right before </Properties> if present
    if let Some(pos) = xml.find("</Properties>") {
        let mut out = String::with_capacity(xml.len() + 64);
        out.push_str(&xml[..pos]);
        out.push_str(&format!("      {}{}{}\n    ", open, new_val, close));
        out.push_str(&xml[pos..]);
        return out;
    }
    xml.to_string()
}

fn read_xml_tag(xml: &str, tag: &str, name_attr: &str) -> Option<String> {
    let open = format!("<{} name=\"{}\">", tag, name_attr);
    let close = format!("</{}>", tag);
    let start = xml.find(&open)? + open.len();
    let end = xml[start..].find(&close)? + start;
    Some(xml[start..end].trim().to_string())
}

fn read_xml_vector2(xml: &str, name_attr: &str) -> Option<(String, String)> {
    let open = format!("<Vector2 name=\"{}\">", name_attr);
    let close = "</Vector2>";
    let start = xml.find(&open)? + open.len();
    let end = xml[start..].find(close)? + start;
    let body = &xml[start..end];
    let x_start = body.find("<X>")? + 3;
    let x_end = body[x_start..].find("</X>")? + x_start;
    let y_start = body.find("<Y>")? + 3;
    let y_end = body[y_start..].find("</Y>")? + y_start;
    Some((
        body[x_start..x_end].trim().to_string(),
        body[y_start..y_end].trim().to_string(),
    ))
}

fn replace_xml_vector2(xml: &str, name_attr: &str, new_x: &str, new_y: &str) -> String {
    let open = format!("<Vector2 name=\"{}\">", name_attr);
    let close = "</Vector2>";
    let replacement_inner = format!("\n\t\t\t\t<X>{}</X>\n\t\t\t\t<Y>{}</Y>\n\t\t\t", new_x, new_y);
    if let Some(start) = xml.find(&open) {
        let after_open = start + open.len();
        if let Some(rel_end) = xml[after_open..].find(close) {
            let end = after_open + rel_end;
            let mut out = String::with_capacity(xml.len() + 32);
            out.push_str(&xml[..after_open]);
            out.push_str(&replacement_inner);
            out.push_str(&xml[end..]);
            return out;
        }
    }
    if let Some(pos) = xml.find("</Properties>") {
        let mut out = String::with_capacity(xml.len() + 96);
        out.push_str(&xml[..pos]);
        out.push_str(&format!("      {}{}{}\n    ", open, replacement_inner, close));
        out.push_str(&xml[pos..]);
        return out;
    }
    xml.to_string()
}

pub fn patch_global_basic_settings_xml(
    existing: Option<&str>,
    cfg: &RobloxSettings,
    fps_cfg: Option<&FpsSettings>,
) -> String {
    let mut xml = match existing {
        Some(s) if s.contains("<Properties>") => s.to_string(),
        _ => String::from(
            "<roblox xmlns:xmime=\"http://www.w3.org/2005/05/xmlmime\" version=\"4\">\n  <Item class=\"UserGameSettings\" referent=\"RBX0\">\n    <Properties>\n      <token name=\"SavedQualityLevel\">3</token>\n      <int name=\"GraphicsQualityLevel\">3</int>\n      <float name=\"MasterVolume\">0.5</float>\n      <float name=\"MouseSensitivity\">1</float>\n      <bool name=\"Fullscreen\">false</bool>\n      <token name=\"ControlMode\">1</token>\n      <bool name=\"PerformanceStatsVisible\">false</bool>\n      <token name=\"ComputerCameraMovementMode\">0</token>\n    </Properties>\n  </Item>\n</roblox>\n",
        ),
    };

    let quality_token = if cfg.auto_quality {
        0
    } else {
        cfg.graphics_quality.clamp(1, 10)
    };
    xml = replace_xml_tag(&xml, "token", "SavedQualityLevel", &quality_token.to_string());
    xml = replace_xml_tag(
        &xml,
        "int",
        "GraphicsQualityLevel",
        &cfg.graphics_quality.clamp(1, 10).to_string(),
    );
    xml = replace_xml_tag(
        &xml,
        "float",
        "MasterVolume",
        &format!("{:.2}", cfg.master_volume.clamp(0.0, 1.0)),
    );
    let sens_s = format!("{:.2}", cfg.mouse_sensitivity.clamp(0.1, 4.0));
    xml = replace_xml_tag(&xml, "float", "MouseSensitivity", &sens_s);
    xml = replace_xml_vector2(&xml, "MouseSensitivityFirstPerson", &sens_s, &sens_s);
    xml = replace_xml_vector2(&xml, "MouseSensitivityThirdPerson", &sens_s, &sens_s);
    xml = replace_xml_tag(
        &xml,
        "bool",
        "Fullscreen",
        if cfg.fullscreen { "true" } else { "false" },
    );
    xml = replace_xml_tag(
        &xml,
        "token",
        "ControlMode",
        if cfg.shift_lock { "1" } else { "0" },
    );
    xml = replace_xml_tag(
        &xml,
        "bool",
        "PerformanceStatsVisible",
        if cfg.performance_stats { "true" } else { "false" },
    );
    xml = replace_xml_tag(
        &xml,
        "token",
        "ComputerCameraMovementMode",
        &cfg.camera_mode.xml_token().to_string(),
    );
    if let Some(fps) = fps_cfg {
        if fps.enabled {
            let cap = if fps.target_fps >= 999 {
                240
            } else {
                fps.target_fps.clamp(5, 240)
            };
            xml = replace_xml_tag(&xml, "int", "FramerateCap", &cap.to_string());
        }
    }

    xml
}

pub fn load_from_roblox_files(
    installs: &[RobloxInstall],
    roblox_cfg: &mut RobloxSettings,
    fps_cfg: &mut FpsSettings,
) -> Result<String, String> {
    let mut loaded_parts: Vec<String> = Vec::new();

    if let Some(xml_path) = global_basic_settings_path() {
        if let Ok(xml) = fs::read_to_string(&xml_path) {
            if let Some(q) = read_xml_tag(&xml, "token", "SavedQualityLevel")
                .and_then(|v| v.parse::<u8>().ok())
            {
                if q == 0 {
                    roblox_cfg.auto_quality = true;
                } else {
                    roblox_cfg.auto_quality = false;
                    roblox_cfg.graphics_quality = q.clamp(1, 10);
                }
            }
            if let Some(vol) = read_xml_tag(&xml, "float", "MasterVolume")
                .and_then(|v| v.parse::<f32>().ok())
            {
                roblox_cfg.master_volume = vol.clamp(0.0, 1.0);
            }
            if let Some(sens) = read_xml_tag(&xml, "float", "MouseSensitivity")
                .and_then(|v| v.parse::<f32>().ok())
            {
                roblox_cfg.mouse_sensitivity = sens.clamp(0.1, 4.0);
            }
            if let Some(fs_val) = read_xml_tag(&xml, "bool", "Fullscreen") {
                roblox_cfg.fullscreen = fs_val == "true";
            }
            if let Some(sl) = read_xml_tag(&xml, "token", "ControlMode") {
                roblox_cfg.shift_lock = sl != "0";
            }
            if let Some(ps) = read_xml_tag(&xml, "bool", "PerformanceStatsVisible") {
                roblox_cfg.performance_stats = ps == "true";
            }
            if let Some(cm) = read_xml_tag(&xml, "token", "ComputerCameraMovementMode")
                .and_then(|v| v.parse::<u32>().ok())
            {
                roblox_cfg.camera_mode = CameraMode::from_xml_token(cm);
            }
            loaded_parts.push("GlobalBasicSettings_13.xml".to_string());
        }
    }

    if let Some(ff_path) = client_app_settings_path(installs) {
        if let Ok(text) = fs::read_to_string(&ff_path) {
            if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(&text) {
                if let Some(fps) = map
                    .get("DFIntTaskSchedulerTargetFps")
                    .and_then(|v| v.as_i64())
                {
                    fps_cfg.enabled = true;
                    fps_cfg.target_fps = (fps as u32).clamp(15, 999);
                }
                if map
                    .get("FFlagDebugGraphicsPreferVulkan")
                    .and_then(|v| v.as_bool())
                    == Some(true)
                {
                    roblox_cfg.renderer = RendererMode::Vulkan;
                } else if map
                    .get("FFlagDebugGraphicsPreferOpenGL")
                    .and_then(|v| v.as_bool())
                    == Some(true)
                {
                    roblox_cfg.renderer = RendererMode::OpenGL;
                } else if map
                    .get("FFlagDebugGraphicsPreferD3D11")
                    .and_then(|v| v.as_bool())
                    == Some(true)
                {
                    roblox_cfg.renderer = RendererMode::D3D11;
                } else {
                    roblox_cfg.renderer = RendererMode::Auto;
                }
                roblox_cfg.disable_shadows = map
                    .get("FIntRenderShadowIntensity")
                    .and_then(|v| v.as_i64())
                    == Some(0);
                roblox_cfg.low_textures = map
                    .get("DFFlagTextureQualityOverrideEnabled")
                    .and_then(|v| v.as_bool())
                    == Some(true);
                roblox_cfg.disable_post_fx = map
                    .get("FFlagDisablePostFx")
                    .and_then(|v| v.as_bool())
                    == Some(true);
                roblox_cfg.disable_telemetry = map
                    .get("FFlagDebugDisableTelemetryEphemeralCounter")
                    .and_then(|v| v.as_bool())
                    == Some(true);

                loaded_parts.push("ClientAppSettings.json".to_string());
            }
        }
    }

    if let Some(st_path) = app_storage_path() {
        if let Ok(text) = fs::read_to_string(&st_path) {
            if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(&text) {
                if let Some(theme) = map.get("AuthenticatedTheme").and_then(|v| v.as_str()) {
                    roblox_cfg.dark_mode = theme.eq_ignore_ascii_case("dark");
                    loaded_parts.push("appStorage.json".to_string());
                }
            }
        }
    }

    if loaded_parts.is_empty() {
        Err("Arquivos de configuração do Roblox não encontrados ainda neste PC.".to_string())
    } else {
        Ok(format!("Carregado: {}", loaded_parts.join(" + ")))
    }
}

pub fn clear_fastflags_file(installs: &[RobloxInstall]) -> Result<String, String> {
    let ff_path = client_app_settings_path(installs)
        .ok_or_else(|| "Não foi possível localizar ClientSettings.".to_string())?;
    if ff_path.exists() {
        fs::remove_file(&ff_path)
            .map_err(|e| format!("Falha ao remover ClientAppSettings.json: {}", e))?;
        Ok("FastFlags locais removidas (Roblox voltará ao comportamento padrão).".to_string())
    } else {
        Ok("Nenhuma FastFlag local ativa no momento.".to_string())
    }
}

pub fn save_fastflags_only(
    installs: &[RobloxInstall],
    roblox_cfg: &RobloxSettings,
    fps_cfg: &FpsSettings,
) -> Result<String, String> {
    let ff_path = client_app_settings_path(installs)
        .ok_or_else(|| "Não foi possível resolver %LOCALAPPDATA% para ClientSettings.".to_string())?;
    if let Some(parent) = ff_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Falha ao criar pasta ClientSettings: {}", e))?;
    }
    let existing = fs::read_to_string(&ff_path).ok();
    if existing.is_some() {
        let bak = ff_path.with_extension("json.bak");
        let _ = fs::copy(&ff_path, &bak);
    }
    let merged = build_fastflags_map(existing.as_deref(), roblox_cfg, fps_cfg);
    let pretty = serde_json::to_string_pretty(&merged).map_err(|e| e.to_string())?;
    fs::write(&ff_path, pretty).map_err(|e| format!("Falha ao gravar FastFlags: {}", e))?;
    Ok(ff_path.display().to_string())
}

pub fn read_disk_shift_lock_enabled() -> Option<bool> {
    let xml_path = global_basic_settings_path()?;
    let xml = fs::read_to_string(&xml_path).ok()?;
    let sl = read_xml_tag(&xml, "token", "ControlMode")?;
    Some(sl == "1")
}

pub fn apply_shift_lock_and_fps_to_xml(
    shift_lock: bool,
    fps_cfg: &FpsSettings,
) -> Result<String, String> {
    let xml_path = global_basic_settings_path()
        .ok_or_else(|| "Não foi possível localizar %LOCALAPPDATA%\\Roblox.".to_string())?;
    if let Some(parent) = xml_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Falha ao criar pasta Roblox: {}", e))?;
    }
    let existing = fs::read_to_string(&xml_path).ok();
    if existing.is_some() {
        let bak = xml_path.with_extension("xml.bak");
        if !bak.exists() {
            let _ = fs::copy(&xml_path, &bak);
        }
    }
    let mut xml = match existing {
        Some(s) if s.contains("<Properties>") => s,
        _ => patch_global_basic_settings_xml(None, &RobloxSettings::default(), Some(fps_cfg)),
    };
    xml = replace_xml_tag(
        &xml,
        "token",
        "ControlMode",
        if shift_lock { "1" } else { "0" },
    );
    if fps_cfg.enabled {
        let cap = if fps_cfg.target_fps >= 999 {
            240
        } else {
            fps_cfg.target_fps.clamp(15, 240)
        };
        xml = replace_xml_tag(&xml, "int", "FramerateCap", &cap.to_string());
    }
    fs::write(&xml_path, xml)
        .map_err(|e| format!("Falha ao gravar GlobalBasicSettings_13.xml: {}", e))?;
    Ok(if shift_lock {
        "Shift Lock (ControlMode=1) aplicado no GlobalBasicSettings_13.xml! Reabra o Roblox para ativar."
            .to_string()
    } else {
        "Shift Lock desativado no GlobalBasicSettings_13.xml.".to_string()
    })
}

pub fn save_all_roblox_settings(
    installs: &[RobloxInstall],
    roblox_cfg: &RobloxSettings,
    fps_cfg: &FpsSettings,
    all_user_ids: &[u64],
) -> Result<String, String> {
    let ff_saved = save_fastflags_only(installs, roblox_cfg, fps_cfg)?;

    let xml_path = global_basic_settings_path()
        .ok_or_else(|| "Não foi possível localizar %LOCALAPPDATA%\\Roblox.".to_string())?;
    if let Some(parent) = xml_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Falha ao criar pasta Roblox: {}", e))?;
    }
    let existing_xml = fs::read_to_string(&xml_path).ok();
    if existing_xml.is_some() {
        let bak = xml_path.with_extension("xml.bak");
        let _ = fs::copy(&xml_path, &bak);
    }
    let patched = patch_global_basic_settings_xml(existing_xml.as_deref(), roblox_cfg, Some(fps_cfg));
    fs::write(&xml_path, patched)
        .map_err(|e| format!("Falha ao gravar GlobalBasicSettings_13.xml: {}", e))?;

    let _ = apply_roblox_dark_mode(None, roblox_cfg.dark_mode, all_user_ids);

    Ok(format!(
        "Salvo em {}, {} e tema ({})",
        xml_path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy(),
        PathBuf::from(&ff_saved)
            .file_name()
            .unwrap_or_default()
            .to_string_lossy(),
        if roblox_cfg.dark_mode { "Dark Mode" } else { "Light Mode" }
    ))
}
