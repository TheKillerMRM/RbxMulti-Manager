#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod i18n;
mod models;
mod perf_monitor;
mod roblox_api;
mod roblox_config;
mod storage;
mod ui;
mod updater;
mod web_login;
mod win_engine;

use macroquad::prelude::*;
use models::*;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use ui::{
    arrow_button, avatar_color_for, bars_to_sensitivity, begin_clip, button,
    decode_circular_avatar_texture, draw_brand_icon, draw_card, draw_pill, draw_rounded_rect,
    end_clip, sensitivity_to_bars, slider_f32, soft_button, step_bars_control, text_input,
    toggle_switch, truncate_for_width, volume_bars_control, Theme, UiFonts, UiState,
};
use win_engine::MultiInstanceLock;

#[derive(Debug, Clone)]
struct CliArgs {
    screenshot: Option<PathBuf>,
    self_test: Option<PathBuf>,
    open_login_modal: bool,
    open_account_config: bool,
    open_perf_editor: bool,
    open_config_profiles: bool,
    open_profile_editor: bool,
    open_sensor_picker: bool,
    demo_mode: bool,
    start_minimized: bool,
    lang_override: Option<i18n::AppLanguage>,
    initial_tab: Option<usize>,
    win_w: i32,
    win_h: i32,
}

fn parse_cli_args() -> CliArgs {
    let args: Vec<String> = std::env::args().collect();
    let mut screenshot = None;
    let mut self_test = None;
    let mut open_login_modal = false;
    let mut open_account_config = false;
    let mut open_perf_editor = false;
    let mut open_config_profiles = false;
    let mut open_profile_editor = false;
    let mut open_sensor_picker = false;
    let mut demo_mode = false;
    let mut start_minimized = false;
    let mut lang_override = None;
    let mut initial_tab = None;
    let mut win_w = 1180;
    let mut win_h = 740;
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--screenshot" && i + 1 < args.len() {
            screenshot = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else if args[i] == "--self-test" && i + 1 < args.len() {
            self_test = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else if args[i] == "--open-login-modal" {
            open_login_modal = true;
            i += 1;
        } else if args[i] == "--open-account-config" {
            open_account_config = true;
            i += 1;
        } else if args[i] == "--perf-editor" {
            open_perf_editor = true;
            i += 1;
        } else if args[i] == "--config-profiles" {
            open_config_profiles = true;
            i += 1;
        } else if args[i] == "--profile-editor" {
            open_profile_editor = true;
            i += 1;
        } else if args[i] == "--open-sensors" {
            open_sensor_picker = true;
            i += 1;
        } else if args[i] == "--demo" {
            demo_mode = true;
            i += 1;
        } else if args[i] == "--minimized" {
            start_minimized = true;
            i += 1;
        } else if args[i] == "--lang" && i + 1 < args.len() {
            lang_override = match args[i + 1].to_ascii_lowercase().as_str() {
                "auto" => Some(i18n::AppLanguage::Auto),
                "pt" => Some(i18n::AppLanguage::Pt),
                "en" => Some(i18n::AppLanguage::En),
                "es" => Some(i18n::AppLanguage::Es),
                "zh" => Some(i18n::AppLanguage::Zh),
                "ja" => Some(i18n::AppLanguage::Ja),
                _ => None,
            };
            i += 2;
        } else if args[i] == "--tab" && i + 1 < args.len() {
            initial_tab = args[i + 1].parse::<usize>().ok();
            i += 2;
        } else if args[i] == "--width" && i + 1 < args.len() {
            if let Ok(v) = args[i + 1].parse::<i32>() {
                win_w = v.clamp(320, 3840);
            }
            i += 2;
        } else if args[i] == "--height" && i + 1 < args.len() {
            if let Ok(v) = args[i + 1].parse::<i32>() {
                win_h = v.clamp(400, 2160);
            }
            i += 2;
        } else {
            i += 1;
        }
    }
    CliArgs {
        screenshot,
        self_test,
        open_login_modal,
        open_account_config,
        open_perf_editor,
        open_config_profiles,
        open_profile_editor,
        open_sensor_picker,
        demo_mode,
        start_minimized,
        lang_override,
        initial_tab,
        win_w,
        win_h,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PerfSubTab {
    Dashboard,
    OverlayEditor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ConfigSubTab {
    General,
    ProfilesList,
    ProfileEditor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LoginModalTab {
    OfficialWeb,
    ManualCookie,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WindowRangePreset {
    Global,
    Fast1To3,
    Short2To6,
    Mid2To10,
    Normal5To12,
    Safe10To16,
}

impl WindowRangePreset {
    fn label(self) -> &'static str {
        match self {
            WindowRangePreset::Global => "Global",
            WindowRangePreset::Fast1To3 => "1-3m",
            WindowRangePreset::Short2To6 => "2-6m",
            WindowRangePreset::Mid2To10 => "2-10m",
            WindowRangePreset::Normal5To12 => "5-12m",
            WindowRangePreset::Safe10To16 => "10-16m",
        }
    }

    fn bounds_minutes(self) -> Option<(u32, u32)> {
        match self {
            WindowRangePreset::Global => None,
            WindowRangePreset::Fast1To3 => Some((1, 3)),
            WindowRangePreset::Short2To6 => Some((2, 6)),
            WindowRangePreset::Mid2To10 => Some((2, 10)),
            WindowRangePreset::Normal5To12 => Some((5, 12)),
            WindowRangePreset::Safe10To16 => Some((10, 16)),
        }
    }

    fn next(self) -> Self {
        match self {
            WindowRangePreset::Global => WindowRangePreset::Fast1To3,
            WindowRangePreset::Fast1To3 => WindowRangePreset::Short2To6,
            WindowRangePreset::Short2To6 => WindowRangePreset::Mid2To10,
            WindowRangePreset::Mid2To10 => WindowRangePreset::Normal5To12,
            WindowRangePreset::Normal5To12 => WindowRangePreset::Safe10To16,
            WindowRangePreset::Safe10To16 => WindowRangePreset::Global,
        }
    }
}

#[derive(Debug, Clone)]
struct WindowAfkSchedule {
    remaining_secs: f64,
    total_secs: f64,
    preset: WindowRangePreset,
}

enum WorkerMsg {
    AccountValidated {
        account_id: String,
        result: Result<roblox_api::AuthUserInfo, String>,
    },
    WebLoginFinished {
        group: String,
        note: String,
        cookie: Option<String>,
        info: Result<roblox_api::AuthUserInfo, String>,
        cancelled: bool,
    },
    LaunchResult {
        account_id: String,
        username: String,
        result: Result<u32, String>,
    },
    AntiAfkDone {
        report: win_engine::AntiAfkPulseReport,
        manual: bool,
    },
    AvatarLoaded {
        user_id: u64,
        bytes: Vec<u8>,
    },
    AvatarsRefreshDone {
        updated: usize,
        total: usize,
        notify_user: bool,
    },
    UpdateReleasesLoaded {
        result: Result<Vec<updater::ReleaseInfo>, String>,
        manual: bool,
    },
    UpdateInstallDone {
        result: Result<updater::InstallOutcome, String>,
    },
    SystemScanDone {
        full: bool,
        installs: Option<Vec<RobloxInstall>>,
        instances: Vec<RunningInstance>,
        disk_shift_lock: Option<Option<bool>>,
        live_xml: Option<roblox_config::LiveGameXmlSettings>,
        force_xml: bool,
    },
    RobloxVersionChecked(Option<String>),
    RobloxClientUpdateDone {
        result: Result<Vec<RobloxInstall>, String>,
        latest_version: Option<String>,
    },
    Notify {
        message: String,
        is_error: bool,
    },
}

struct Toast {
    text: String,
    is_error: bool,
    expires_at: f64,
}

struct App {
    cli: CliArgs,
    state: PersistedState,
    active_tab: Tab,
    mutex_lock: MultiInstanceLock,
    installs: Vec<RobloxInstall>,
    latest_roblox_version: Option<String>,
    roblox_client_updating: bool,
    instances: Vec<RunningInstance>,
    running_pids: HashMap<String, u32>,
    pending_launch_links: Vec<(String, Instant)>,
    disk_shift_lock: Option<bool>,
    live_game_xml: roblox_config::LiveGameXmlSettings,
    last_seen_xml_mtime: u64,
    last_scan_time: f64,
    last_full_scan_time: f64,
    last_fps_sample_time: f64,
    last_avatar_refresh_time: f64,
    avatar_refresh_in_flight: bool,
    f8_pending: Arc<AtomicBool>,

    // Login & Per-Account Config Modal state
    login_modal_open: bool,
    login_modal_tab: LoginModalTab,
    web_login_in_progress: bool,
    web_login_cancel_flag: Option<Arc<AtomicBool>>,
    config_modal_account_id: Option<String>,
    config_modal_scroll: f32,
    profile_picker_account_id: Option<String>,
    profile_picker_scroll: f32,
    relogin_prompt_account_id: Option<String>,
    relogin_target_account_id: Option<String>,
    relogin_auto_launch: bool,
    resized_pids: HashMap<u32, (i32, i32)>,

    // Inputs for adding accounts & custom FPS
    input_cookie: String,
    input_alias: String,
    input_note: String,
    input_acc_fps: String,
    input_acc_place_id: String,
    input_global_fps: String,
    input_new_cfg_profile_name: String,
    input_new_cfg_profile_fps: String,
    input_new_cfg_profile_place: String,
    config_subtab: ConfigSubTab,
    cfg_profile_draft: AccountProfile,
    cfg_profile_draft_fps: Option<u32>,
    cfg_profile_draft_anti_afk: bool,
    input_group_idx: usize,
    mask_cookie: bool,
    search_query: String,
    group_filter_idx: usize,
    active_input: Option<String>,
    accounts_scroll: f32,
    accounts_scrollbar_dragging: bool,
    afk_windows_scroll: f32,
    afk_windows_scrollbar_dragging: bool,
    tab_scroll: f32,
    tab_scrollbar_dragging: bool,

    // Anti-AFK runtime state
    last_wall_tick: Instant,
    anti_afk_elapsed: f64,
    anti_afk_target_secs: f64,
    anti_afk_in_flight: bool,
    anti_afk_pulses_total: u64,
    anti_afk_last_pulse_label: String,
    afk_disabled_pids: HashSet<u32>,
    afk_initialized_pids: HashSet<u32>,
    afk_window_timers: HashMap<u32, WindowAfkSchedule>,
    window_numbers: HashMap<u32, usize>,
    next_window_number: usize,
    highlighted_window: Option<(u32, Instant)>,

    // Telemetry / logs / notifications
    logs: Vec<LogEntry>,
    toast: Option<Toast>,
    fps_history: Vec<f32>,
    fps_preview_single: bool,
    perf_engine: perf_monitor::PerfMonitorEngine,
    perf_last_active: bool,
    perf_last_pids: Vec<u32>,
    perf_last_targets: Vec<perf_monitor::OverlayTarget>,
    perf_overlay_pids: HashSet<u32>,
    perf_overlay_disabled_pids: HashSet<u32>,
    perf_subtab: PerfSubTab,
    editor_selected_id: Option<String>,
    editor_move_all: bool,
    editor_dragging: bool,
    editor_dragging_all: bool,
    editor_resize_corner: Option<u8>,
    editor_resize_anchor: (f32, f32),
    editor_drag_start: Vec2,
    editor_drag_orig: (f32, f32),
    editor_list_scroll: f32,
    editor_unsaved: bool,
    editor_profile_name: String,
    sensor_picker_open: bool,
    sensor_picker_for_editor: bool,
    sensor_picker_query: String,
    sensor_picker_group_idx: usize,
    sensor_picker_scroll: f32,
    cpu_history: Vec<f32>,
    gpu_history: Vec<f32>,
    last_perf_sample_time: f64,
    avatars: HashMap<u64, Texture2D>,
    avatar_requested: HashSet<u64>,
    _tray_handle: Option<win_engine::SystemTrayHandle>,
    minimized_startup_applied: bool,
    input_github_repo: String,
    update_checking: bool,
    update_downloading: bool,
    pending_update_exit: bool,
    scan_in_flight: bool,
    fastflags_preview_key: String,
    fastflags_preview_json: String,
    update_status_text: String,
    available_releases: Vec<updater::ReleaseInfo>,
    worker_tx: Sender<WorkerMsg>,
    worker_rx: Receiver<WorkerMsg>,

    // Verification counters
    frame_count: u64,
    hud_items_drawn: usize,
    window_lowered: bool,
}

const GROUPS: [&str; 4] = ["Principal", "Farm", "Alt", "Teste"];
const GROUP_FILTERS: [&str; 5] = ["Todas", "Principal", "Farm", "Alt", "Teste"];

fn now_hms() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let h = (secs / 3600) % 24;
    let m = (secs / 60) % 60;
    let s = secs % 60;
    format!("{:02}:{:02}:{:02}", h, m, s)
}

fn make_demo_avatar_texture(bg: [u8; 3], shirt: [u8; 3], skin: [u8; 3], hair: [u8; 3]) -> Texture2D {
    let size = 64usize;
    let mut rgba = vec![0u8; size * size * 4];
    let c = (size as f32) * 0.5;
    let rad = c - 1.5;

    for y in 0..size {
        for x in 0..size {
            let fx = (x as f32) + 0.5;
            let fy = (y as f32) + 0.5;
            let dx = fx - c;
            let dy = fy - c;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist > rad + 1.0 {
                continue;
            }
            let alpha = ((rad + 1.0 - dist).clamp(0.0, 1.0) * 255.0) as u8;

            let grad = (fy / (size as f32)).clamp(0.0, 1.0);
            let mut rgb = [
                (bg[0] as f32 * (1.08 - grad * 0.28)).clamp(0.0, 255.0) as u8,
                (bg[1] as f32 * (1.08 - grad * 0.28)).clamp(0.0, 255.0) as u8,
                (bg[2] as f32 * (1.08 - grad * 0.28)).clamp(0.0, 255.0) as u8,
            ];

            let sx = (fx - c) / 22.0;
            let sy = (fy - 54.0) / 17.0;
            if sx * sx + sy * sy <= 1.0 {
                rgb = shirt;
            }

            if (fx - c).abs() <= 4.5 && fy >= 36.0 && fy <= 43.0 {
                rgb = [
                    (skin[0] as f32 * 0.90) as u8,
                    (skin[1] as f32 * 0.90) as u8,
                    (skin[2] as f32 * 0.90) as u8,
                ];
            }

            let hx = (fx - c).abs();
            let hy = (fy - 26.5).abs();
            let in_head = (hx <= 11.5 && hy <= 10.5)
                || ((hx - 7.0).max(0.0).powi(2) + (hy - 6.0).max(0.0).powi(2) <= 21.0);
            if in_head {
                rgb = skin;
            }

            if in_head && fy <= 21.0 {
                rgb = hair;
            } else if (fx - c).abs() <= 12.5 && fy >= 13.0 && fy <= 19.5 {
                let hdx = (fx - c) / 13.0;
                let hdy = (fy - 18.0) / 6.5;
                if hdx * hdx + hdy * hdy <= 1.0 {
                    rgb = hair;
                }
            }

            let e1 = ((fx - (c - 4.2)).powi(2) + (fy - 26.2).powi(2)).sqrt();
            let e2 = ((fx - (c + 4.2)).powi(2) + (fy - 26.2).powi(2)).sqrt();
            if e1 <= 1.7 || e2 <= 1.7 {
                rgb = [22, 26, 36];
            }

            let sm_dx = fx - c;
            let sm_dy = fy - 30.8;
            if sm_dx.abs() <= 4.2 && (sm_dy - (sm_dx * sm_dx * 0.08)).abs() <= 0.85 {
                rgb = [48, 36, 36];
            }

            if dist >= rad - 1.4 && dist <= rad {
                rgb = [
                    ((rgb[0] as u16 + 220) / 2).min(255) as u8,
                    ((rgb[1] as u16 + 235) / 2).min(255) as u8,
                    ((rgb[2] as u16 + 255) / 2).min(255) as u8,
                ];
            }

            let idx = (y * size + x) * 4;
            rgba[idx] = rgb[0];
            rgba[idx + 1] = rgb[1];
            rgba[idx + 2] = rgb[2];
            rgba[idx + 3] = alpha;
        }
    }
    let tex = Texture2D::from_rgba8(size as u16, size as u16, &rgba);
    tex.set_filter(FilterMode::Linear);
    tex
}

fn build_demo_showcase_state() -> (PersistedState, Vec<RunningInstance>, HashMap<String, u32>) {
    let mut state = PersistedState::default();
    state.perf_settings.enabled = true;
    state.perf_settings.ensure_profiles_seeded();
    state.fps_settings.enabled = true;
    state.fps_settings.target_fps = 60;
    state.roblox_settings.dark_mode = true;
    state.roblox_settings.shift_lock = true;
    state.launch_settings.auto_enable_mutex = true;
    state.launch_settings.place_id_or_url = "2753915549".to_string();

    let prof_max = AccountProfile {
        use_custom: true,
        override_graphics: true,
        auto_quality: false,
        eco_mode: false,
        graphics_quality: 10,
        renderer: RendererMode::D3D11,
        low_cpu_mode: false,
        low_gpu_mode: false,
        disable_shadows: false,
        low_textures: false,
        disable_post_fx: false,
        disable_telemetry: true,
        mute_audio: false,
        override_volume: true,
        master_volume: 0.7,
        override_sensitivity: true,
        mouse_sensitivity: 1.0,
        compact_window: false,
        resolution: ResolutionPreset::FullHd1080,
        camera_mode: CameraMode::Default,
        fullscreen: false,
        shift_lock: true,
        performance_stats: false,
        override_extras: true,
        dark_mode: true,
        perf_overlay: true,
        auto_place_id: "2753915549".to_string(),
        applied_profile_name: Some("Qualidade Máx.".to_string()),
    };
    let mut prof_farm = AccountProfile::light_farm();
    prof_farm.override_extras = true;
    prof_farm.perf_overlay = true;
    prof_farm.applied_profile_name = Some("Farm Leve".to_string());

    let mut prof_eco = AccountProfile::eco_afk();
    prof_eco.override_extras = true;
    prof_eco.perf_overlay = false;
    prof_eco.auto_place_id = "2753915549".to_string();
    prof_eco.applied_profile_name = Some("Eco AFK".to_string());

    let prof_pvp = AccountProfile {
        use_custom: true,
        override_graphics: true,
        auto_quality: false,
        eco_mode: false,
        graphics_quality: 6,
        renderer: RendererMode::D3D11,
        low_cpu_mode: false,
        low_gpu_mode: false,
        disable_shadows: true,
        low_textures: false,
        disable_post_fx: true,
        disable_telemetry: true,
        mute_audio: false,
        override_volume: true,
        master_volume: 0.6,
        override_sensitivity: true,
        mouse_sensitivity: 0.68,
        compact_window: false,
        resolution: ResolutionPreset::Hd720,
        camera_mode: CameraMode::Classic,
        fullscreen: false,
        shift_lock: true,
        performance_stats: false,
        override_extras: true,
        dark_mode: true,
        perf_overlay: true,
        auto_place_id: String::new(),
        applied_profile_name: Some("PvP 144 FPS".to_string()),
    };

    state.saved_config_profiles = vec![
        SavedConfigProfile {
            id: "demo-prof-eco".to_string(),
            name: "Eco AFK".to_string(),
            custom_fps: Some(24),
            anti_afk: true,
            profile: prof_eco.clone(),
        },
        SavedConfigProfile {
            id: "demo-prof-farm".to_string(),
            name: "Farm Leve".to_string(),
            custom_fps: Some(30),
            anti_afk: true,
            profile: prof_farm.clone(),
        },
        SavedConfigProfile {
            id: "demo-prof-pvp".to_string(),
            name: "PvP 144 FPS".to_string(),
            custom_fps: Some(144),
            anti_afk: false,
            profile: prof_pvp.clone(),
        },
        SavedConfigProfile {
            id: "demo-prof-max".to_string(),
            name: "Qualidade Máx.".to_string(),
            custom_fps: Some(144),
            anti_afk: false,
            profile: prof_max.clone(),
        },
    ];

    state.accounts = vec![
        Account {
            id: "sim-1".to_string(),
            username: "NovaBloxMain".to_string(),
            display_name: "NovaBlox".to_string(),
            user_id: 91042101,
            group: "Principal".to_string(),
            note: "Conta principal • Gráficos no máximo + Overlay HUD".to_string(),
            cookie_enc: String::new(),
            cookie_plain: "SIMULATED_DEMO_SESSION_TOKEN_01".to_string(),
            selected: true,
            status: AccountStatus::Running,
            custom_fps: Some(144),
            anti_afk: false,
            last_checked: "Agora".to_string(),
            is_demo: false,
            profile: prof_max,
        },
        Account {
            id: "sim-2".to_string(),
            username: "FarmBot_Alpha".to_string(),
            display_name: "Farm Alpha".to_string(),
            user_id: 91042102,
            group: "Farm".to_string(),
            note: "Farm ativo 24h • Vulkan 30 FPS".to_string(),
            cookie_enc: String::new(),
            cookie_plain: "SIMULATED_DEMO_SESSION_TOKEN_02".to_string(),
            selected: true,
            status: AccountStatus::Running,
            custom_fps: Some(30),
            anti_afk: true,
            last_checked: "Agora".to_string(),
            is_demo: false,
            profile: prof_farm.clone(),
        },
        Account {
            id: "sim-3".to_string(),
            username: "AFK_Miner01".to_string(),
            display_name: "Miner 01".to_string(),
            user_id: 91042103,
            group: "AFK".to_string(),
            note: "Modo Eco AFK • Mínimo de CPU/GPU".to_string(),
            cookie_enc: String::new(),
            cookie_plain: "SIMULATED_DEMO_SESSION_TOKEN_03".to_string(),
            selected: true,
            status: AccountStatus::Running,
            custom_fps: Some(24),
            anti_afk: true,
            last_checked: "Agora".to_string(),
            is_demo: false,
            profile: prof_eco.clone(),
        },
        Account {
            id: "sim-4".to_string(),
            username: "AFK_Miner02".to_string(),
            display_name: "Miner 02".to_string(),
            user_id: 91042104,
            group: "AFK".to_string(),
            note: "Reserva Eco AFK • Entrada direta no jogo".to_string(),
            cookie_enc: String::new(),
            cookie_plain: "SIMULATED_DEMO_SESSION_TOKEN_04".to_string(),
            selected: false,
            status: AccountStatus::Valid,
            custom_fps: Some(24),
            anti_afk: true,
            last_checked: "Há 2 min".to_string(),
            is_demo: false,
            profile: prof_eco,
        },
        Account {
            id: "sim-5".to_string(),
            username: "TradeVault_PT".to_string(),
            display_name: "Trade Vault".to_string(),
            user_id: 91042105,
            group: "Trade".to_string(),
            note: "Cofre de trocas e itens raros".to_string(),
            cookie_enc: String::new(),
            cookie_plain: "SIMULATED_DEMO_SESSION_TOKEN_05".to_string(),
            selected: false,
            status: AccountStatus::Valid,
            custom_fps: Some(30),
            anti_afk: true,
            last_checked: "Há 4 min".to_string(),
            is_demo: false,
            profile: prof_farm,
        },
        Account {
            id: "sim-6".to_string(),
            username: "PvP_Striker".to_string(),
            display_name: "Striker".to_string(),
            user_id: 91042106,
            group: "Principal".to_string(),
            note: "Competitivo 144 FPS • Sem sombras".to_string(),
            cookie_enc: String::new(),
            cookie_plain: "SIMULATED_DEMO_SESSION_TOKEN_06".to_string(),
            selected: false,
            status: AccountStatus::Valid,
            custom_fps: Some(144),
            anti_afk: false,
            last_checked: "Há 5 min".to_string(),
            is_demo: false,
            profile: prof_pvp,
        },
    ];

    let instances = vec![
        RunningInstance {
            pid: 41024,
            hwnd: 900101,
            title: "Roblox".to_string(),
            exe_path: r"C:\Users\Player\AppData\Local\Roblox\Versions\version-7a4f92c8e10b4d2a\RobloxPlayerBeta.exe".to_string(),
            linked_account: Some("NovaBloxMain".to_string()),
            low_priority: false,
        },
        RunningInstance {
            pid: 41892,
            hwnd: 900102,
            title: "Roblox".to_string(),
            exe_path: r"C:\Users\Player\AppData\Local\Roblox\Versions\version-7a4f92c8e10b4d2a\RobloxPlayerBeta.exe".to_string(),
            linked_account: Some("FarmBot_Alpha".to_string()),
            low_priority: true,
        },
        RunningInstance {
            pid: 42310,
            hwnd: 900103,
            title: "Roblox".to_string(),
            exe_path: r"C:\Users\Player\AppData\Local\Roblox\Versions\version-7a4f92c8e10b4d2a\RobloxPlayerBeta.exe".to_string(),
            linked_account: Some("AFK_Miner01".to_string()),
            low_priority: true,
        },
    ];

    let mut running_pids = HashMap::new();
    running_pids.insert("sim-1".to_string(), 41024);
    running_pids.insert("sim-2".to_string(), 41892);
    running_pids.insert("sim-3".to_string(), 42310);

    (state, instances, running_pids)
}

impl App {
    fn new(cli: CliArgs) -> Self {
        let automated = cli.screenshot.is_some() || cli.self_test.is_some();
        let demo = cli.demo_mode;
        let sandboxed = automated || demo;
        let (mut state, demo_instances, demo_running_pids) = if demo {
            build_demo_showcase_state()
        } else if automated {
            (PersistedState::default(), Vec::new(), HashMap::new())
        } else {
            (storage::load_state(), Vec::new(), HashMap::new())
        };
        state.perf_settings.ensure_profiles_seeded();
        if let Some(lang) = cli.lang_override {
            state.app_settings.language = lang;
        }
        let initial_github_repo = state.app_settings.github_repo.clone();
        let tray_handle = if !automated {
            Some(win_engine::SystemTrayHandle::start())
        } else {
            None
        };
        let initial_releases = if demo {
            vec![
                updater::ReleaseInfo {
                    tag: "v1.1.0".to_string(),
                    name: "RbxMulti Manager v1.1.0".to_string(),
                    published_at: "2026-12-28".to_string(),
                    download_url: None,
                    asset_name: Some("RbxMultiManager-Setup.exe".to_string()),
                    html_url: "https://github.com/TheKillerMRM/RbxMulti-Manager/releases".to_string(),
                },
                updater::ReleaseInfo {
                    tag: "v1.0.0".to_string(),
                    name: "RbxMulti Manager v1.0.0".to_string(),
                    published_at: "2026-12-20".to_string(),
                    download_url: None,
                    asset_name: Some("RbxMultiManager-Setup.exe".to_string()),
                    html_url: "https://github.com/TheKillerMRM/RbxMulti-Manager/releases".to_string(),
                },
            ]
        } else {
            Vec::new()
        };
        let start_config_subtab = if cli.open_profile_editor {
            ConfigSubTab::ProfileEditor
        } else if cli.open_config_profiles {
            ConfigSubTab::ProfilesList
        } else {
            ConfigSubTab::General
        };
        let mut init_draft = AccountProfile::default();
        init_draft.override_graphics = true;
        init_draft.override_volume = true;
        init_draft.override_sensitivity = true;
        let initial_profile_name = state.perf_settings.active_profile.clone();

        let installs = if demo {
            vec![RobloxInstall {
                version_name: "version-7a4f92c8e10b4d2a".to_string(),
                exe_path: r"C:\Users\Player\AppData\Local\Roblox\Versions\version-7a4f92c8e10b4d2a\RobloxPlayerBeta.exe".to_string(),
                dir_path: r"C:\Users\Player\AppData\Local\Roblox\Versions\version-7a4f92c8e10b4d2a".to_string(),
            }]
        } else {
            win_engine::find_roblox_installs()
        };
        let instances = if demo {
            demo_instances
        } else {
            win_engine::enumerate_roblox_instances()
        };
        let disk_shift_lock = if sandboxed {
            Some(true)
        } else {
            roblox_config::read_disk_shift_lock_enabled()
        };
        let (worker_tx, worker_rx) = mpsc::channel();
        let initial_global_fps = state.fps_settings.target_fps.to_string();
        let start_modal = cli.open_login_modal;
        let start_config_modal = if cli.open_account_config {
            state
                .accounts
                .get(1)
                .or_else(|| state.accounts.first())
                .map(|a| a.id.clone())
        } else {
            None
        };
        let start_sensor_picker = cli.open_sensor_picker;
        let start_perf_subtab = if cli.open_perf_editor {
            PerfSubTab::OverlayEditor
        } else {
            PerfSubTab::Dashboard
        };
        let start_editor_selected = if cli.open_perf_editor {
            state
                .perf_settings
                .layout
                .items
                .iter()
                .find(|it| it.kind == OverlayItemKind::Value)
                .map(|it| it.id.clone())
        } else {
            None
        };
        let start_tab = if cli.open_perf_editor || cli.open_sensor_picker {
            Tab::PerfMonitor
        } else if cli.open_config_profiles || cli.open_profile_editor {
            Tab::RobloxConfig
        } else {
            match cli.initial_tab {
                Some(1) => Tab::MultiInstance,
                Some(2) => Tab::FpsLimiter,
                Some(3) => Tab::RobloxConfig,
                Some(4) => Tab::AntiAfk,
                Some(5) => Tab::PerfMonitor,
                Some(6) => Tab::AppSettings,
                _ => Tab::Accounts,
            }
        };

        let perf_engine = perf_monitor::PerfMonitorEngine::new(sandboxed);

        let mut app = Self {
            cli,
            state,
            active_tab: start_tab,
            mutex_lock: MultiInstanceLock::new(),
            installs,
            latest_roblox_version: None,
            roblox_client_updating: false,
            instances,
            running_pids: demo_running_pids,
            pending_launch_links: Vec::new(),
            disk_shift_lock,
            live_game_xml: roblox_config::LiveGameXmlSettings::default(),
            last_seen_xml_mtime: 0,
            last_scan_time: 0.0,
            last_full_scan_time: 0.0,
            last_fps_sample_time: 0.0,
            last_avatar_refresh_time: 0.0,
            avatar_refresh_in_flight: false,
            f8_pending: Arc::new(AtomicBool::new(false)),
            login_modal_open: start_modal,
            login_modal_tab: LoginModalTab::OfficialWeb,
            web_login_in_progress: false,
            web_login_cancel_flag: None,
            config_modal_account_id: start_config_modal,
            config_modal_scroll: 0.0,
            profile_picker_account_id: None,
            profile_picker_scroll: 0.0,
            relogin_prompt_account_id: None,
            relogin_target_account_id: None,
            relogin_auto_launch: false,
            resized_pids: HashMap::new(),
            input_cookie: String::new(),
            input_alias: String::new(),
            input_note: String::new(),
            input_acc_fps: String::new(),
            input_acc_place_id: String::new(),
            input_global_fps: initial_global_fps.clone(),
            input_new_cfg_profile_name: String::new(),
            input_new_cfg_profile_fps: initial_global_fps,
            input_new_cfg_profile_place: String::new(),
            config_subtab: start_config_subtab,
            cfg_profile_draft: init_draft,
            cfg_profile_draft_fps: Some(60),
            cfg_profile_draft_anti_afk: true,
            input_group_idx: 0,
            mask_cookie: true,
            search_query: String::new(),
            group_filter_idx: 0,
            active_input: None,
            accounts_scroll: 0.0,
            accounts_scrollbar_dragging: false,
            afk_windows_scroll: 0.0,
            afk_windows_scrollbar_dragging: false,
            tab_scroll: 0.0,
            tab_scrollbar_dragging: false,
            last_wall_tick: Instant::now(),
            anti_afk_elapsed: 0.0,
            anti_afk_target_secs: 600.0,
            anti_afk_in_flight: false,
            anti_afk_pulses_total: 0,
            anti_afk_last_pulse_label: "Aguardando próximo ciclo".to_string(),
            afk_disabled_pids: HashSet::new(),
            afk_initialized_pids: HashSet::new(),
            afk_window_timers: HashMap::new(),
            window_numbers: HashMap::new(),
            next_window_number: 1,
            highlighted_window: None,
            logs: Vec::new(),
            toast: None,
            fps_history: vec![60.0; 48],
            fps_preview_single: false,
            perf_engine,
            perf_last_active: false,
            perf_last_pids: Vec::new(),
            perf_last_targets: Vec::new(),
            perf_overlay_pids: HashSet::new(),
            perf_overlay_disabled_pids: HashSet::new(),
            perf_subtab: start_perf_subtab,
            editor_selected_id: start_editor_selected,
            editor_move_all: false,
            editor_dragging: false,
            editor_dragging_all: false,
            editor_resize_corner: None,
            editor_resize_anchor: (0.0, 0.0),
            editor_drag_start: vec2(0.0, 0.0),
            editor_drag_orig: (0.0, 0.0),
            editor_list_scroll: 0.0,
            editor_unsaved: false,
            editor_profile_name: initial_profile_name,
            sensor_picker_open: start_sensor_picker,
            sensor_picker_for_editor: false,
            sensor_picker_query: String::new(),
            sensor_picker_group_idx: 0,
            sensor_picker_scroll: 0.0,
            cpu_history: vec![0.0; 36],
            gpu_history: vec![0.0; 36],
            last_perf_sample_time: 0.0,
            avatars: HashMap::new(),
            avatar_requested: HashSet::new(),
            _tray_handle: tray_handle,
            minimized_startup_applied: false,
            input_github_repo: initial_github_repo,
            update_checking: false,
            update_downloading: false,
            pending_update_exit: false,
            scan_in_flight: false,
            fastflags_preview_key: String::new(),
            fastflags_preview_json: String::new(),
            update_status_text: format!("v{}", updater::APP_VERSION),
            available_releases: initial_releases,
            worker_tx,
            worker_rx,
            frame_count: 0,
            hud_items_drawn: 0,
            window_lowered: false,
        };

        app.anti_afk_target_secs = app.roll_interval_secs(WindowRangePreset::Global);
        app.sync_window_numbers();
        app.ensure_window_timers();

        if demo {
            let _ = app.mutex_lock.enable_simulated();
            app.anti_afk_elapsed = 348.0;
            app.anti_afk_target_secs = 600.0;
            app.anti_afk_pulses_total = 18;
            app.anti_afk_last_pulse_label = "Há 1 min • @AFK_Miner01".to_string();
            app.perf_overlay_pids.insert(41024);
            app.perf_overlay_pids.insert(41892);
            app.afk_disabled_pids.insert(41024);
            app.afk_initialized_pids.insert(41024);
            app.afk_initialized_pids.insert(41892);
            app.afk_initialized_pids.insert(42310);

            let demo_palettes: [(u64, [u8; 3], [u8; 3], [u8; 3], [u8; 3]); 6] = [
                (91042101, [26, 78, 128], [56, 189, 248], [244, 206, 174], [38, 46, 72]),
                (91042102, [22, 92, 68], [16, 185, 129], [238, 198, 165], [58, 42, 30]),
                (91042103, [108, 68, 22], [245, 158, 11], [240, 202, 168], [45, 38, 34]),
                (91042104, [82, 46, 122], [168, 85, 247], [232, 192, 160], [32, 28, 48]),
                (91042105, [28, 86, 108], [34, 211, 238], [245, 210, 180], [72, 48, 32]),
                (91042106, [118, 34, 62], [244, 63, 94], [236, 194, 162], [28, 30, 38]),
            ];
            for (uid, bg, shirt, skin, hair) in demo_palettes {
                app.avatars
                    .insert(uid, make_demo_avatar_texture(bg, shirt, skin, hair));
            }
            app.push_log(
                "Demonstração",
                "Modo demonstração ativo (contas simuladas — nenhum dado real foi lido ou alterado).",
                false,
            );
        } else if !app.is_automated() && app.state.launch_settings.auto_enable_mutex {
            let _ = app.mutex_lock.enable();
        }

        app.push_log(
            "Sistema",
            &format!(
                "RbxMulti Manager iniciado. {} instalação(ões) Roblox e {} instância(s) detectadas.",
                app.installs.len(),
                app.instances.len()
            ),
            false,
        );
        if app.mutex_lock.is_active() {
            let note = app.mutex_lock.status_note().to_string();
            app.push_log("Multi-Instância", &note, false);
        }
        if !app.is_sandboxed() {
            let f8_flag = app.f8_pending.clone();
            thread::spawn(move || loop {
                thread::sleep(Duration::from_millis(100));
                if win_engine::is_f8_pressed_global() {
                    f8_flag.store(true, Ordering::Relaxed);
                    macroquad::window::miniquad::window::schedule_update();
                }
            });

            let ids: Vec<u64> = app
                .state
                .accounts
                .iter()
                .filter(|a| !a.is_demo && a.user_id > 0)
                .map(|a| a.user_id)
                .collect();
            for uid in ids {
                app.ensure_avatar_loaded(uid);
            }
            app.refresh_all_avatars(false);
            app.sync_from_live_roblox_xml(true);
            if app.state.app_settings.auto_update {
                app.trigger_update_check(false);
            }
            // Check live Roblox WindowsPlayer version asynchronously so we can alert / auto-update before Error 280
            {
                let tx_ver = app.worker_tx.clone();
                thread::spawn(move || {
                    let latest = roblox_api::fetch_latest_roblox_client_version().ok();
                    let _ = tx_ver.send(WorkerMsg::RobloxVersionChecked(latest));
                    macroquad::window::miniquad::window::schedule_update();
                });
            }
        }
        app
    }

    fn trigger_update_check(&mut self, manual: bool) {
        if self.update_checking {
            return;
        }
        if self.cli.demo_mode {
            self.update_status_text = format!("v{} • v1.1.0 (Demo)", updater::APP_VERSION);
            if manual {
                self.notify("Modo demonstração: lista de versões simulada atualizada.", false);
            }
            return;
        }
        self.update_checking = true;
        self.update_status_text = "Verificando...".to_string();
        let repo = self.state.app_settings.github_repo.clone();
        let tx = self.worker_tx.clone();
        thread::spawn(move || {
            let result = updater::fetch_github_releases(&repo);
            let _ = tx.send(WorkerMsg::UpdateReleasesLoaded { result, manual });
            macroquad::window::miniquad::window::schedule_update();
        });
    }

    fn trigger_release_install(&mut self, rel: updater::ReleaseInfo) {
        if self.update_downloading {
            return;
        }
        if self.cli.demo_mode {
            self.notify(
                &format!("Modo demonstração: versão {} selecionada (simulação).", rel.tag),
                false,
            );
            return;
        }
        self.update_downloading = true;
        self.update_status_text = format!("Baixando {}...", rel.tag);
        let tx = self.worker_tx.clone();
        thread::spawn(move || {
            let result = updater::download_and_install_release(&rel);
            let _ = tx.send(WorkerMsg::UpdateInstallDone { result });
            macroquad::window::miniquad::window::schedule_update();
        });
    }

    /// Reads Roblox's GlobalBasicSettings_13.xml and synchronizes in-game Volume, Sensitivity,
    /// and Graphics into RbxMulti's UI without ever overwriting the game's file.
    /// When the user modifies settings inside Roblox (newer file mtime), non-Eco accounts
    /// automatically sync to the new in-game values so they are never overwritten on next launch.
    fn sync_from_live_roblox_xml(&mut self, force: bool) {
        if self.is_sandboxed() {
            return;
        }
        let Some(live) = roblox_config::read_live_game_xml_settings() else {
            return;
        };
        self.apply_live_xml_settings(live, force);
    }

    fn apply_live_xml_settings(&mut self, live: roblox_config::LiveGameXmlSettings, force: bool) {
        if self.is_sandboxed() {
            return;
        }
        let mtime_changed =
            live.modified_epoch_secs > 0 && live.modified_epoch_secs != self.last_seen_xml_mtime;
        if !force && !mtime_changed {
            return;
        }
        let _external_game_edit = self.last_seen_xml_mtime > 0
            && live.modified_epoch_secs > self.last_seen_xml_mtime;

        self.last_seen_xml_mtime = live.modified_epoch_secs;
        self.live_game_xml = live.clone();

        let mut state_changed = false;
        if let Some(vol) = live.master_volume {
            if (self.state.roblox_settings.master_volume - vol).abs() > 0.005 {
                self.state.roblox_settings.master_volume = vol;
                state_changed = true;
            }
        }
        if let Some(sens) = live.mouse_sensitivity {
            if (self.state.roblox_settings.mouse_sensitivity - sens).abs() > 0.005 {
                self.state.roblox_settings.mouse_sensitivity = sens;
                state_changed = true;
            }
        }
        if let Some(auto_q) = live.auto_quality {
            if self.state.roblox_settings.auto_quality != auto_q {
                self.state.roblox_settings.auto_quality = auto_q;
                state_changed = true;
            }
        }
        if let Some(gq) = live.graphics_quality {
            if self.state.roblox_settings.graphics_quality != gq {
                self.state.roblox_settings.graphics_quality = gq;
                state_changed = true;
            }
        }
        if let Some(fs_on) = live.fullscreen {
            self.state.roblox_settings.fullscreen = fs_on;
        }
        if let Some(sl) = live.shift_lock {
            self.state.roblox_settings.shift_lock = sl;
            self.disk_shift_lock = Some(sl);
        }
        if let Some(ps) = live.performance_stats {
            self.state.roblox_settings.performance_stats = ps;
        }
        if let Some(cm) = live.camera_mode {
            self.state.roblox_settings.camera_mode = cm;
        }

        // Sync ONLY accounts that follow the game (override_* == false).
        // NEVER clear or overwrite an account's explicitly saved individual overrides!
        for acc in &mut self.state.accounts {
            if acc.profile.eco_mode {
                continue;
            }
            if let Some(vol) = live.master_volume {
                if !acc.profile.override_volume && !acc.profile.mute_audio {
                    acc.profile.master_volume = vol;
                }
            }
            if let Some(sens) = live.mouse_sensitivity {
                if !acc.profile.override_sensitivity {
                    acc.profile.mouse_sensitivity = sens;
                }
            }
            if let Some(gq) = live.graphics_quality {
                if !acc.profile.override_graphics {
                    acc.profile.graphics_quality = gq;
                }
            }
        }

        if state_changed {
            self.save_if_interactive();
        }
    }

    fn ensure_avatar_loaded(&mut self, user_id: u64) {
        if user_id == 0
            || self.is_sandboxed()
            || self.avatars.contains_key(&user_id)
            || self.avatar_requested.contains(&user_id)
        {
            return;
        }
        self.avatar_requested.insert(user_id);

        let cache_path = storage::avatar_cache_path(user_id);
        if let Ok(bytes) = std::fs::read(&cache_path) {
            if let Some(tex) = decode_circular_avatar_texture(&bytes) {
                self.avatars.insert(user_id, tex);
                return;
            }
        }

        self.refresh_avatar_force(user_id);
    }

    fn refresh_avatar_force(&mut self, user_id: u64) {
        if user_id == 0 || self.is_sandboxed() {
            return;
        }
        self.avatar_requested.insert(user_id);
        let cache_path = storage::avatar_cache_path(user_id);
        let tx = self.worker_tx.clone();
        thread::spawn(move || {
            if let Ok(bytes) = roblox_api::fetch_avatar_headshot_png(user_id) {
                let prev = std::fs::read(&cache_path).ok();
                if prev.as_deref() != Some(bytes.as_slice()) {
                    let _ = std::fs::write(&cache_path, &bytes);
                    let _ = tx.send(WorkerMsg::AvatarLoaded { user_id, bytes });
                    macroquad::window::miniquad::window::schedule_update();
                }
            }
        });
    }

    fn refresh_all_avatars(&mut self, notify_user: bool) {
        if self.is_sandboxed() || self.avatar_refresh_in_flight {
            if self.cli.demo_mode && notify_user {
                self.notify("Modo demonstração: avatares simulados já estão atualizados.", false);
            }
            return;
        }
        let mut ids: Vec<u64> = self
            .state
            .accounts
            .iter()
            .filter(|a| !a.is_demo && a.user_id > 0)
            .map(|a| a.user_id)
            .collect();
        ids.sort_unstable();
        ids.dedup();
        if ids.is_empty() {
            if notify_user {
                self.notify("Nenhuma conta conectada para atualizar avatares.", false);
            }
            return;
        }
        self.avatar_refresh_in_flight = true;
        self.last_avatar_refresh_time = get_time();
        if notify_user {
            self.notify(
                &format!("Atualizando avatares de {} conta(s)...", ids.len()),
                false,
            );
        }
        let tx = self.worker_tx.clone();
        thread::spawn(move || {
            let total = ids.len();
            let mut updated = 0usize;
            for user_id in ids {
                if let Ok(bytes) = roblox_api::fetch_avatar_headshot_png(user_id) {
                    let cache_path = storage::avatar_cache_path(user_id);
                    let prev = std::fs::read(&cache_path).ok();
                    if prev.as_deref() != Some(bytes.as_slice()) {
                        let _ = std::fs::write(&cache_path, &bytes);
                        let _ = tx.send(WorkerMsg::AvatarLoaded { user_id, bytes });
                        updated += 1;
                    }
                }
            }
            let _ = tx.send(WorkerMsg::AvatarsRefreshDone {
                updated,
                total,
                notify_user,
            });
            macroquad::window::miniquad::window::schedule_update();
        });
    }

    fn is_automated(&self) -> bool {
        self.cli.screenshot.is_some() || self.cli.self_test.is_some()
    }

    fn is_sandboxed(&self) -> bool {
        self.is_automated() || self.cli.demo_mode
    }

    fn save_if_interactive(&mut self) {
        if !self.is_sandboxed() {
            if let Err(e) = storage::save_state(&mut self.state) {
                self.notify(&e, true);
            }
        }
    }

    fn push_log(&mut self, category: &str, message: &str, is_error: bool) {
        self.logs.insert(
            0,
            LogEntry {
                timestamp: now_hms(),
                category: category.to_string(),
                message: message.to_string(),
                is_error,
            },
        );
        if self.logs.len() > 60 {
            self.logs.truncate(60);
        }
    }

    fn notify(&mut self, msg: &str, is_error: bool) {
        self.toast = Some(Toast {
            text: msg.to_string(),
            is_error,
            expires_at: get_time() + 4.8,
        });
        self.push_log(if is_error { "Erro" } else { "Ação" }, msg, is_error);
    }

    fn spawn_system_scan(&mut self, full: bool, force_xml: bool) {
        if self.cli.demo_mode || self.scan_in_flight {
            return;
        }
        self.scan_in_flight = true;
        let now = get_time();
        self.last_scan_time = now;
        if full {
            self.last_full_scan_time = now;
        }
        let sandboxed = self.is_sandboxed();
        let tx = self.worker_tx.clone();
        thread::spawn(move || {
            let installs = if full {
                Some(win_engine::find_roblox_installs())
            } else {
                None
            };
            let instances = win_engine::enumerate_roblox_instances();
            let disk_shift_lock = if full && !sandboxed {
                Some(roblox_config::read_disk_shift_lock_enabled())
            } else {
                None
            };
            let live_xml = if (full || force_xml) && !sandboxed {
                roblox_config::read_live_game_xml_settings()
            } else {
                None
            };
            let _ = tx.send(WorkerMsg::SystemScanDone {
                full,
                installs,
                instances,
                disk_shift_lock,
                live_xml,
                force_xml,
            });
            macroquad::window::miniquad::window::schedule_update();
        });
    }

    fn refresh_system(&mut self) {
        if self.cli.demo_mode {
            self.last_full_scan_time = get_time();
            self.last_scan_time = get_time();
            return;
        }
        self.installs = win_engine::find_roblox_installs();
        if !self.is_sandboxed() {
            self.disk_shift_lock = roblox_config::read_disk_shift_lock_enabled();
            self.sync_from_live_roblox_xml(false);
        }
        self.last_full_scan_time = get_time();
        self.refresh_instances_fast();
    }

    fn refresh_instances_fast(&mut self) {
        if self.cli.demo_mode {
            self.last_scan_time = get_time();
            return;
        }
        let instances = win_engine::enumerate_roblox_instances();
        self.last_scan_time = get_time();
        self.apply_scanned_instances(instances);
    }

    fn apply_scanned_instances(&mut self, instances: Vec<RunningInstance>) {
        let prev_count = self.instances.len();
        self.instances = instances;

        if !self.is_automated() && self.instances.len() != prev_count {
            let n = self.instances.len();
            self.push_log(
                "Anti-AFK",
                &format!(
                    "Reconhecimento automático: {} janela(s) do Roblox detectada(s).",
                    n
                ),
                false,
            );
            // If a Roblox window just closed, pick up any Volume/Sensitivity/Graphics saved by the game!
            if n < prev_count {
                self.sync_from_live_roblox_xml(false);
            }
        }

        // Remove closed Roblox processes from tracked account PIDs & Anti-AFK exclusions
        self.running_pids
            .retain(|_, pid| win_engine::is_process_alive(*pid));
        self.pending_launch_links
            .retain(|(_, at)| at.elapsed() < Duration::from_secs(35));
        self.afk_disabled_pids
            .retain(|pid| self.instances.iter().any(|i| i.pid == *pid));
        self.afk_initialized_pids
            .retain(|pid| self.instances.iter().any(|i| i.pid == *pid));
        self.perf_overlay_disabled_pids
            .retain(|pid| self.instances.iter().any(|i| i.pid == *pid));
        self.resized_pids
            .retain(|pid, _| self.instances.iter().any(|i| i.pid == *pid));

        // Auto-link newly spawned Roblox child windows (when RobloxPlayerBeta forks a new game PID)
        if !self.pending_launch_links.is_empty() {
            let live_pids: HashSet<u32> = self.instances.iter().map(|i| i.pid).collect();
            for inst in &self.instances {
                let already_linked = self.running_pids.values().any(|&p| p == inst.pid);
                if already_linked {
                    continue;
                }
                if let Some(pos) = self.pending_launch_links.iter().position(|(aid, _)| {
                    self.running_pids
                        .get(aid)
                        .map(|p| !live_pids.contains(p))
                        .unwrap_or(true)
                }) {
                    let (aid, _) = self.pending_launch_links.remove(pos);
                    self.running_pids.insert(aid, inst.pid);
                }
            }
        }
        // If exactly 1 unlinked Roblox window is already open (e.g. after restarting RbxMulti),
        // auto-link it to the saved account matching Roblox's appStorage.json UserId!
        if !self.is_automated() && self.instances.len() == 1 && self.running_pids.is_empty() {
            if let Some(uid) = roblox_config::read_last_logged_in_user_id() {
                if let Some(acc) = self.state.accounts.iter().find(|a| !a.is_demo && a.user_id == uid) {
                    self.running_pids.insert(acc.id.clone(), self.instances[0].pid);
                }
            }
        }

        self.sync_window_numbers();
        self.ensure_window_timers();

        // Sync every account's Running status strictly with live processes
        for acc in &mut self.state.accounts {
            if self.running_pids.contains_key(&acc.id) {
                acc.status = AccountStatus::Running;
            } else if acc.status == AccountStatus::Running {
                acc.status = if acc.is_demo {
                    AccountStatus::Demo
                } else if acc.cookie_plain.len() >= 20 {
                    AccountStatus::Valid
                } else {
                    AccountStatus::Offline
                };
            }
        }

        // Annotate running instances with linked account username & apply per-account runtime optimizations
        let automated = self.is_automated();
        let fg_pid = if !automated {
            win_engine::get_foreground_pid()
        } else {
            0
        };
        for inst in &mut self.instances {
            let linked_acc = self
                .running_pids
                .iter()
                .find(|(_, p)| **p == inst.pid)
                .and_then(|(acc_id, _)| self.state.accounts.iter().find(|a| &a.id == acc_id));

            if let Some(acc) = linked_acc {
                inst.linked_account = Some(acc.username.clone());

                // Apply per-account initial Anti-AFK preference ONCE per newly launched PID,
                // so toggling AFK ON/OFF live in the Anti-AFK tab is NEVER reverted 3 seconds later!
                if self.afk_initialized_pids.insert(inst.pid) && !acc.anti_afk {
                    self.afk_disabled_pids.insert(inst.pid);
                }

                if !automated {
                    let eco = acc.profile.eco_mode;
                    let low_cpu = acc.profile.low_cpu_mode
                        || (self.state.fps_settings.low_cpu_background && inst.pid != fg_pid);
                    let should_be_low = eco || low_cpu;
                    if eco || inst.low_priority != should_be_low {
                        if win_engine::apply_process_eco_mode(inst.pid, eco, low_cpu).is_ok() {
                            inst.low_priority = should_be_low;
                        }
                    }

                    // Apply per-account or global target resolution once per (pid, dimensions)
                    let eff_res = acc
                        .profile
                        .effective_resolution(self.state.roblox_settings.resolution);
                    if let Some((rw, rh)) = eff_res.dimensions() {
                        if inst.hwnd != 0 && self.resized_pids.get(&inst.pid) != Some(&(rw, rh)) {
                            if win_engine::set_window_resolution(inst.hwnd, rw, rh) {
                                self.resized_pids.insert(inst.pid, (rw, rh));
                            }
                        }
                    }
                }
            } else {
                if self.state.fps_settings.low_cpu_background && !automated {
                    let should_be_low = inst.pid != fg_pid;
                    if inst.low_priority != should_be_low {
                        if win_engine::set_process_low_priority(inst.pid, should_be_low).is_ok() {
                            inst.low_priority = should_be_low;
                        }
                    }
                }
                if !automated {
                    if let Some((rw, rh)) = self.state.roblox_settings.resolution.dimensions() {
                        if inst.hwnd != 0 && self.resized_pids.get(&inst.pid) != Some(&(rw, rh)) {
                            if win_engine::set_window_resolution(inst.hwnd, rw, rh) {
                                self.resized_pids.insert(inst.pid, (rw, rh));
                            }
                        }
                    }
                }
            }
        }
    }

    fn start_relogin_for_account(&mut self, account_id: String, auto_launch: bool) {
        self.relogin_prompt_account_id = None;
        self.relogin_target_account_id = Some(account_id);
        self.relogin_auto_launch = auto_launch;
        self.start_official_web_login();
    }

    fn start_official_web_login(&mut self) {
        if self.web_login_in_progress {
            return;
        }
        let exe = match std::env::current_exe() {
            Ok(p) => p,
            Err(e) => {
                self.notify(&format!("Não foi possível iniciar o navegador de login: {}", e), true);
                return;
            }
        };

        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let out_path = std::env::temp_dir().join(format!("rbxmulti_login_res_{}.json", ts));
        let group = GROUPS[self.input_group_idx % GROUPS.len()].to_string();
        let note = self.input_note.trim().to_string();
        let cancel_flag = Arc::new(AtomicBool::new(false));
        self.web_login_cancel_flag = Some(cancel_flag.clone());
        self.web_login_in_progress = true;

        let tx = self.worker_tx.clone();
        self.notify(
            "Janela oficial do Roblox aberta! Faça login para capturar a conta automaticamente.",
            false,
        );

        thread::spawn(move || {
            let spawn_res = Command::new(exe)
                .arg("--web-login")
                .arg(&out_path)
                .spawn();

            let mut child = match spawn_res {
                Ok(c) => c,
                Err(e) => {
                    let _ = tx.send(WorkerMsg::WebLoginFinished {
                        group,
                        note,
                        cookie: None,
                        info: Err(format!("Falha ao abrir janela de login: {}", e)),
                        cancelled: false,
                    });
                    macroquad::window::miniquad::window::schedule_update();
                    return;
                }
            };

            loop {
                if cancel_flag.load(Ordering::Relaxed) {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = std::fs::remove_file(&out_path);
                    let _ = tx.send(WorkerMsg::WebLoginFinished {
                        group,
                        note,
                        cookie: None,
                        info: Err("Login cancelado.".to_string()),
                        cancelled: true,
                    });
                    macroquad::window::miniquad::window::schedule_update();
                    return;
                }
                match child.try_wait() {
                    Ok(Some(_)) => break,
                    Ok(None) => thread::sleep(Duration::from_millis(120)),
                    Err(_) => break,
                }
            }

            let raw = std::fs::read_to_string(&out_path).ok();
            let _ = std::fs::remove_file(&out_path);

            let Some(json_str) = raw else {
                let _ = tx.send(WorkerMsg::WebLoginFinished {
                    group,
                    note,
                    cookie: None,
                    info: Err("Janela fechada antes de concluir o login.".to_string()),
                    cancelled: true,
                });
                macroquad::window::miniquad::window::schedule_update();
                return;
            };

            match serde_json::from_str::<web_login::WebLoginOutput>(&json_str) {
                Ok(out) if out.ok => {
                    if let Some(cookie) = out.cookie {
                        let clean = roblox_api::sanitize_cookie(&cookie);
                        let info = roblox_api::validate_cookie(&clean);
                        let _ = tx.send(WorkerMsg::WebLoginFinished {
                            group,
                            note,
                            cookie: Some(clean),
                            info,
                            cancelled: false,
                        });
                    } else {
                        let _ = tx.send(WorkerMsg::WebLoginFinished {
                            group,
                            note,
                            cookie: None,
                            info: Err("Sessão não retornada pelo navegador.".to_string()),
                            cancelled: false,
                        });
                    }
                }
                Ok(out) if out.cancelled => {
                    let _ = tx.send(WorkerMsg::WebLoginFinished {
                        group,
                        note,
                        cookie: None,
                        info: Err("Login cancelado pelo usuário.".to_string()),
                        cancelled: true,
                    });
                }
                Ok(out) => {
                    let _ = tx.send(WorkerMsg::WebLoginFinished {
                        group,
                        note,
                        cookie: None,
                        info: Err(out
                            .error
                            .unwrap_or_else(|| "Falha ao autenticar no navegador.".to_string())),
                        cancelled: false,
                    });
                }
                Err(e) => {
                    let _ = tx.send(WorkerMsg::WebLoginFinished {
                        group,
                        note,
                        cookie: None,
                        info: Err(format!("Erro ao ler resultado do login: {}", e)),
                        cancelled: false,
                    });
                }
            }
            macroquad::window::miniquad::window::schedule_update();
        });
    }

    fn cancel_official_web_login(&mut self) {
        if let Some(flag) = &self.web_login_cancel_flag {
            flag.store(true, Ordering::Relaxed);
        }
        self.web_login_in_progress = false;
        self.web_login_cancel_flag = None;
    }

    fn add_account(&mut self, validate_online: bool) {
        let cookie = roblox_api::sanitize_cookie(&self.input_cookie);
        if validate_online && cookie.len() < 20 {
            self.notify("Cole um cookie .ROBLOSECURITY válido antes de validar.", true);
            return;
        }

        let alias = self.input_alias.trim();
        let username = if !alias.is_empty() {
            alias.to_string()
        } else {
            format!("Conta_{}", self.state.accounts.len() + 1)
        };
        let group = GROUPS[self.input_group_idx % GROUPS.len()].to_string();
        let note = self.input_note.trim().to_string();
        let id = format!(
            "acc-{}-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis(),
            self.state.accounts.len() + 1
        );

        let status = if validate_online {
            AccountStatus::Checking
        } else if cookie.len() >= 20 {
            AccountStatus::Valid
        } else {
            AccountStatus::Offline
        };

        if let Some(target_id) = self.relogin_target_account_id.take() {
            if let Some(existing) = self.state.accounts.iter_mut().find(|a| a.id == target_id) {
                existing.cookie_plain = cookie.clone();
                existing.status = status;
                existing.last_checked = now_hms();
                self.input_cookie.clear();
                self.input_alias.clear();
                self.input_note.clear();
                self.login_modal_open = false;
                self.active_input = None;
                self.save_if_interactive();
                if validate_online {
                    self.spawn_validate_account(target_id, cookie);
                    self.notify("Cookie atualizado! Validando sessão com o Roblox...", false);
                } else {
                    self.notify("Cookie da conta atualizado localmente.", false);
                }
                return;
            }
        }

        let acc = Account {
            id: id.clone(),
            username: username.clone(),
            display_name: username.clone(),
            user_id: 0,
            group,
            note,
            cookie_enc: String::new(),
            cookie_plain: cookie.clone(),
            selected: true,
            status,
            custom_fps: None,
            anti_afk: true,
            last_checked: now_hms(),
            is_demo: false,
            profile: AccountProfile::default(),
        };

        self.state.accounts.insert(0, acc);
        self.input_cookie.clear();
        self.input_alias.clear();
        self.input_note.clear();
        self.login_modal_open = false;
        self.active_input = None;
        self.save_if_interactive();

        if validate_online {
            self.spawn_validate_account(id, cookie);
            self.notify("Conta adicionada! Validando sessão com o Roblox...", false);
        } else {
            self.notify(&format!("Conta '{}' salva localmente.", username), false);
        }
    }

    fn spawn_validate_account(&self, account_id: String, cookie: String) {
        let tx = self.worker_tx.clone();
        thread::spawn(move || {
            let result = roblox_api::validate_cookie(&cookie);
            let _ = tx.send(WorkerMsg::AccountValidated { account_id, result });
            macroquad::window::miniquad::window::schedule_update();
        });
    }

    fn launch_accounts(&mut self, indices: Vec<usize>) {
        if indices.is_empty() {
            self.notify("Selecione pelo menos uma conta para abrir.", true);
            return;
        }

        let global_target = if self.state.launch_settings.launch_to_home {
            None
        } else {
            roblox_api::parse_launch_target(&self.state.launch_settings.place_id_or_url).ok()
        };
        if !self.state.launch_settings.launch_to_home && global_target.is_none() {
            let all_have_own_game = indices.iter().all(|&i| {
                self.state
                    .accounts
                    .get(i)
                    .map(|a| {
                        !a.profile.auto_place_id.trim().is_empty()
                            && roblox_api::parse_launch_target(&a.profile.auto_place_id).is_ok()
                    })
                    .unwrap_or(false)
            });
            if !all_have_own_game {
                self.notify("Informe um Place ID ou link de jogo do Roblox.", true);
                return;
            }
        }

        if self.cli.demo_mode {
            let mut opened = 0usize;
            for idx in indices {
                if let Some(acc) = self.state.accounts.get_mut(idx) {
                    if !self.running_pids.contains_key(&acc.id) {
                        acc.status = AccountStatus::Running;
                        let pid = 43000 + (self.instances.len() as u32) * 137 + 11;
                        self.running_pids.insert(acc.id.clone(), pid);
                        self.instances.push(RunningInstance {
                            pid,
                            hwnd: 900200 + self.instances.len() as isize,
                            title: "Roblox".to_string(),
                            exe_path: r"C:\Users\Player\AppData\Local\Roblox\Versions\version-7a4f92c8e10b4d2a\RobloxPlayerBeta.exe".to_string(),
                            linked_account: Some(acc.username.clone()),
                            low_priority: acc.profile.eco_mode || acc.profile.low_cpu_mode,
                        });
                        if acc.profile.perf_overlay {
                            self.perf_overlay_pids.insert(pid);
                        }
                        self.afk_initialized_pids.insert(pid);
                        if !acc.anti_afk {
                            self.afk_disabled_pids.insert(pid);
                        }
                        opened += 1;
                    }
                }
            }
            self.sync_window_numbers();
            self.ensure_window_timers();
            if opened > 0 {
                self.notify(
                    &format!("Simulação: {} conta(s) aberta(s) no modo demonstração.", opened),
                    false,
                );
            } else {
                self.notify("Simulação: conta(s) selecionada(s) já estão em execução.", false);
            }
            return;
        }

        if self.state.launch_settings.auto_enable_mutex && !self.mutex_lock.is_active() {
            if let Err(e) = self.mutex_lock.enable() {
                self.notify(&e, true);
            }
        }

        if !self.is_automated()
            && self.instances.is_empty()
            && self.state.roblox_settings.shift_lock
            && self.disk_shift_lock == Some(false)
        {
            let _ = roblox_config::apply_shift_lock_and_fps_to_xml(
                true,
                &self.state.fps_settings,
            );
            self.disk_shift_lock = roblox_config::read_disk_shift_lock_enabled();
        }

        struct LaunchJob {
            account_id: String,
            username: String,
            user_id: u64,
            cookie: String,
            target: Option<roblox_api::ParsedLaunchTarget>,
            roblox_cfg: RobloxSettings,
            fps_cfg: FpsSettings,
            ultra_eco: bool,
            has_override: bool,
            override_fastflags: bool,
            override_graphics: bool,
            override_volume: bool,
            override_sensitivity: bool,
            override_fps: bool,
            override_extras: bool,
            dark_mode: bool,
            eco_mode: bool,
            low_cpu: bool,
        }

        let all_user_ids: Vec<u64> = self
            .state
            .accounts
            .iter()
            .filter(|a| !a.is_demo && a.user_id > 0)
            .map(|a| a.user_id)
            .collect();

        let mut to_launch: Vec<LaunchJob> = Vec::new();
        let mut launch_warnings: Vec<String> = Vec::new();
        for idx in indices {
            if let Some(acc) = self.state.accounts.get(idx) {
                if acc.cookie_plain.len() < 20 {
                    launch_warnings.push(format!(
                        "Conta '{}' ainda não tem sessão real. Clique em '+ Adicionar Conta' para fazer login.",
                        acc.username
                    ));
                    continue;
                }
                let (roblox_cfg, fps_cfg, ultra_eco, has_override) =
                    roblox_config::resolve_account_settings(
                        acc,
                        &self.state.roblox_settings,
                        &self.state.fps_settings,
                    );
                let p = &acc.profile;
                let override_graphics = p.override_graphics || p.eco_mode;
                let override_volume = p.override_volume || p.mute_audio || p.eco_mode;
                let override_sensitivity = p.override_sensitivity;
                let override_fps = acc.custom_fps.is_some() || p.eco_mode;
                let override_fastflags = p.eco_mode
                    || p.low_gpu_mode
                    || p.disable_shadows
                    || p.low_textures
                    || p.disable_post_fx
                    || p.disable_telemetry
                    || p.renderer != RendererMode::Auto;
                let override_extras = p.override_extras;
                let dark_mode = p.dark_mode || p.eco_mode || self.state.roblox_settings.dark_mode;
                let item_target = if !p.auto_place_id.trim().is_empty() {
                    match roblox_api::parse_launch_target(&p.auto_place_id) {
                        Ok(t) => Some(t),
                        Err(_) => {
                            launch_warnings.push(format!(
                                "ID/link de jogo inválido em @{}; usando destino global.",
                                acc.username
                            ));
                            global_target.clone()
                        }
                    }
                } else {
                    global_target.clone()
                };
                to_launch.push(LaunchJob {
                    account_id: acc.id.clone(),
                    username: acc.username.clone(),
                    user_id: acc.user_id,
                    cookie: acc.cookie_plain.clone(),
                    target: item_target,
                    roblox_cfg,
                    fps_cfg,
                    ultra_eco,
                    has_override,
                    override_fastflags,
                    override_graphics,
                    override_volume,
                    override_sensitivity,
                    override_fps,
                    override_extras,
                    dark_mode,
                    eco_mode: acc.profile.eco_mode,
                    low_cpu: acc.profile.low_cpu_mode,
                });
            }
        }
        for w in launch_warnings {
            self.notify(&w, true);
        }

        if to_launch.is_empty() {
            return;
        }
        for job in &to_launch {
            self.pending_launch_links
                .push((job.account_id.clone(), Instant::now()));
        }

        let mut installs_clone = self.installs.clone();
        let job_id = self.state.launch_settings.job_id.clone();
        let delay = self.state.launch_settings.stagger_delay_sec.clamp(0.5, 15.0);
        let tx = self.worker_tx.clone();
        let custom_count = to_launch.iter().filter(|j| j.has_override).count();
        let global_rbx_for_ff = self.state.roblox_settings.clone();
        let global_fps_for_ff = self.state.fps_settings.clone();

        let dest_desc = if to_launch.len() == 1 {
            match &to_launch[0].target {
                Some(t) => format!("no jogo Place ID {}", t.place_id),
                None => "na Página Inicial do Roblox".to_string(),
            }
        } else {
            let direct_cnt = to_launch.iter().filter(|j| j.target.is_some()).count();
            match &global_target {
                Some(t) => format!("no jogo Place ID {}", t.place_id),
                None if direct_cnt > 0 => format!(
                    "({} direto em jogo + {} na Página Inicial)",
                    direct_cnt,
                    to_launch.len() - direct_cnt
                ),
                None => "na Página Inicial do Roblox".to_string(),
            }
        };
        let profile_note = if custom_count > 0 {
            format!(" ({} com perfil próprio/Eco)", custom_count)
        } else {
            String::new()
        };
        self.notify(
            &format!(
                "Iniciando {} instância(s) {}{}...",
                to_launch.len(),
                dest_desc,
                profile_note
            ),
            false,
        );

        thread::spawn(move || {
            // 0. Prevent Roblox Error 280 ("Your version of Roblox may be out of date"):
            // Always re-scan local installs and verify against live Roblox client version before spawning RobloxPlayerBeta.exe.
            let fresh_installs = win_engine::find_roblox_installs();
            if !fresh_installs.is_empty() {
                installs_clone = fresh_installs;
            }
            if let Ok(live_ver) = roblox_api::fetch_latest_roblox_client_version() {
                let _ = tx.send(WorkerMsg::RobloxVersionChecked(Some(live_ver.clone())));
                if let Some(pos) = installs_clone
                    .iter()
                    .position(|i| i.version_name.eq_ignore_ascii_case(&live_ver))
                {
                    if pos > 0 {
                        let matched = installs_clone.remove(pos);
                        installs_clone.insert(0, matched);
                    }
                } else {
                    let cur_v = installs_clone
                        .first()
                        .map(|i| i.version_name.as_str())
                        .unwrap_or("não encontrado");
                    let _ = tx.send(WorkerMsg::Notify {
                        message: format!(
                            "Cliente Roblox desatualizado ({} -> {}). Atualizando automaticamente para evitar Erro 280...",
                            cur_v, live_ver
                        ),
                        is_error: false,
                    });
                    macroquad::window::miniquad::window::schedule_update();
                    match win_engine::update_roblox_client(Some(&live_ver)) {
                        Ok(mut updated) => {
                            if let Some(pos) = updated
                                .iter()
                                .position(|i| i.version_name.eq_ignore_ascii_case(&live_ver))
                            {
                                if pos > 0 {
                                    let matched = updated.remove(pos);
                                    updated.insert(0, matched);
                                }
                            }
                            if !updated.is_empty() {
                                installs_clone = updated.clone();
                                let _ = roblox_config::save_fastflags_only(
                                    &installs_clone,
                                    &global_rbx_for_ff,
                                    &global_fps_for_ff,
                                );
                            }
                            let _ = tx.send(WorkerMsg::RobloxClientUpdateDone {
                                result: Ok(updated),
                                latest_version: Some(live_ver.clone()),
                            });
                            macroquad::window::miniquad::window::schedule_update();
                        }
                        Err(e) => {
                            let _ = tx.send(WorkerMsg::RobloxClientUpdateDone {
                                result: Err(e),
                                latest_version: Some(live_ver.clone()),
                            });
                            macroquad::window::miniquad::window::schedule_update();
                        }
                    }
                }
            }
            let install = installs_clone.first().cloned();

            let multi_launch = to_launch.len() > 1;
            let any_eco = to_launch.iter().any(|j| j.eco_mode);
            let any_graphics = to_launch.iter().any(|j| j.override_graphics);
            let any_volume = to_launch.iter().any(|j| j.override_volume);
            let any_sensitivity = to_launch.iter().any(|j| j.override_sensitivity);
            let any_fps = to_launch.iter().any(|j| j.override_fps);
            let any_extras = to_launch.iter().any(|j| j.override_extras);
            let any_ff = to_launch
                .iter()
                .any(|j| j.override_fastflags || j.override_fps || j.ultra_eco);
            let all_muted = !to_launch.is_empty()
                && to_launch
                    .iter()
                    .all(|j| j.eco_mode || (j.override_volume && j.roblox_cfg.master_volume <= 0.01));
            let any_disk_override =
                any_graphics || any_volume || any_sensitivity || any_fps || any_extras || any_ff;
            // Only restore temporary XML overrides after launch for Eco AFK or multi-account batches.
            // When launching a single non-Eco account whose Volume/Sensitivity/Graphics the user
            // explicitly modified in RbxMulti, keep their intentional edit persisted on disk!
            // If every launched account is Eco/AFK muted, keep MasterVolume = 0.00 persisted so Roblox never resets it.
            let should_restore_xml = multi_launch || any_eco;
            let restore_volume_after = should_restore_xml && any_volume && !all_muted;
            let disk_backup = if any_disk_override {
                Some(roblox_config::capture_launch_disk_backup(&installs_clone))
            } else {
                None
            };

            for (i, item) in to_launch.into_iter().enumerate() {
                if i > 0 {
                    // Ensure enough stagger when accounts have different profiles so Roblox reads
                    // its own ClientAppSettings.json & XML before the next account overwrites them.
                    let eff_delay = if any_disk_override { delay.max(3.5) } else { delay };
                    thread::sleep(Duration::from_secs_f32(eff_delay));
                }
                if item.dark_mode {
                    let _ = roblox_config::apply_roblox_dark_mode(
                        if item.user_id > 0 { Some(item.user_id) } else { None },
                        true,
                        &all_user_ids,
                    );
                    let _ = roblox_api::set_user_theme(&item.cookie, true);
                }
                if item.override_graphics
                    || item.override_volume
                    || item.override_sensitivity
                    || item.override_fps
                    || item.override_fastflags
                    || item.ultra_eco
                {
                    let _ = roblox_config::apply_account_launch_config_selective(
                        &installs_clone,
                        &item.roblox_cfg,
                        &item.fps_cfg,
                        item.ultra_eco,
                        item.override_fastflags,
                        item.override_graphics,
                        item.override_volume,
                        item.override_sensitivity,
                        item.override_fps,
                    );
                }
                if item.override_extras {
                    roblox_config::apply_account_launch_extras(&item.roblox_cfg);
                }
                let res = roblox_api::fetch_auth_ticket(&item.cookie).and_then(|ticket| {
                    win_engine::launch_roblox_instance(
                        install.as_ref(),
                        &ticket,
                        item.target.as_ref(),
                        &job_id,
                    )
                });
                if let Ok(pid) = res {
                    if pid > 0 && (item.eco_mode || item.low_cpu) {
                        let _ = win_engine::apply_process_eco_mode(pid, item.eco_mode, item.low_cpu);
                    }
                }
                let _ = tx.send(WorkerMsg::LaunchResult {
                    account_id: item.account_id,
                    username: item.username,
                    result: res,
                });
                macroquad::window::miniquad::window::schedule_update();
            }
            if let Some(backup) = disk_backup {
                if should_restore_xml || any_ff {
                    thread::sleep(Duration::from_secs(10));
                    roblox_config::restore_launch_disk_backup(
                        &installs_clone,
                        &backup,
                        should_restore_xml && any_graphics,
                        restore_volume_after,
                        should_restore_xml && any_sensitivity,
                        should_restore_xml && any_fps,
                        any_ff,
                    );
                    if should_restore_xml && any_extras {
                        roblox_config::restore_launch_extras_backup(&backup);
                    }
                }
            }
        });
    }

    fn roll_interval_secs(&self, preset: WindowRangePreset) -> f64 {
        let cfg = &self.state.anti_afk_settings;
        if let Some((min_m, max_m)) = preset.bounds_minutes() {
            let lo = (min_m.clamp(1, 18) * 60) as u64;
            let hi = (max_m.clamp(min_m.clamp(1, 18), 18) * 60) as u64;
            return win_engine::rand_range_u64(lo, hi).clamp(30, 1080) as f64;
        }
        if cfg.random_interval {
            let min_m = cfg.min_interval_minutes.clamp(1, 18);
            let max_m = cfg.max_interval_minutes.clamp(min_m, 18);
            let lo = (min_m * 60) as u64;
            let hi = (max_m * 60) as u64;
            if hi > lo {
                win_engine::rand_range_u64(lo, hi).clamp(30, 1080) as f64
            } else {
                // Even when min == max, add natural +-25s jitter safely under Roblox's 20 min kick
                let base = lo;
                let jitter_lo = base.saturating_sub(25).max(30);
                let jitter_hi = (base + 25).min(1080);
                win_engine::rand_range_u64(jitter_lo, jitter_hi) as f64
            }
        } else {
            (cfg.interval_minutes.clamp(1, 18) * 60) as f64
        }
    }

    fn sync_window_numbers(&mut self) {
        self.window_numbers
            .retain(|pid, _| self.instances.iter().any(|i| i.pid == *pid));
        if self.window_numbers.is_empty() {
            self.next_window_number = 1;
        }
        let pids: Vec<u32> = self.instances.iter().map(|i| i.pid).collect();
        for pid in pids {
            if !self.window_numbers.contains_key(&pid) {
                let n = self.next_window_number;
                self.next_window_number += 1;
                self.window_numbers.insert(pid, n);
            }
        }
    }

    fn window_short_label(&self, inst: &RunningInstance) -> String {
        let num = self.window_numbers.get(&inst.pid).copied().unwrap_or(1);
        match &inst.linked_account {
            Some(u) => format!("Janela #{} (@{})", num, u),
            None => format!("Janela #{}", num),
        }
    }

    fn window_short_label_by_pid(&self, pid: u32) -> String {
        if let Some(inst) = self.instances.iter().find(|i| i.pid == pid) {
            return self.window_short_label(inst);
        }
        if let Some(num) = self.window_numbers.get(&pid) {
            format!("Janela #{}", num)
        } else {
            format!("Janela {}", pid)
        }
    }

    fn window_badge_label(&self, inst: &RunningInstance) -> String {
        let num = self.window_numbers.get(&inst.pid).copied().unwrap_or(1);
        match &inst.linked_account {
            Some(u) => format!("JANELA #{}  •  @{}", num, u),
            None => format!("JANELA #{}  •  ROBLOX", num),
        }
    }

    fn is_window_highlighted(&self, pid: u32) -> bool {
        if let Some((h_pid, at)) = self.highlighted_window {
            h_pid == pid && at.elapsed().as_secs_f32() < 2.8
        } else {
            false
        }
    }

    fn ensure_window_timers(&mut self) {
        self.afk_window_timers
            .retain(|pid, _| self.instances.iter().any(|i| i.pid == *pid));
        let pids: Vec<u32> = self.instances.iter().map(|i| i.pid).collect();
        for pid in pids {
            if !self.afk_window_timers.contains_key(&pid) {
                let mut secs = self.roll_interval_secs(WindowRangePreset::Global);
                // Avoid two accounts landing on the exact same second when multiple open at once
                let clash = self
                    .afk_window_timers
                    .values()
                    .any(|s| (s.remaining_secs - secs).abs() < 15.0);
                if clash {
                    let nudge = win_engine::rand_range_u64(18, 52) as f64;
                    if secs + nudge <= 1080.0 {
                        secs += nudge;
                    } else {
                        secs = (secs - nudge).max(30.0);
                    }
                }
                self.afk_window_timers.insert(
                    pid,
                    WindowAfkSchedule {
                        remaining_secs: secs,
                        total_secs: secs,
                        preset: WindowRangePreset::Global,
                    },
                );
            }
        }
    }

    fn reroll_all_afk_timers(&mut self) {
        self.anti_afk_elapsed = 0.0;
        self.anti_afk_target_secs = self.roll_interval_secs(WindowRangePreset::Global);
        let entries: Vec<(u32, WindowRangePreset)> = self
            .afk_window_timers
            .iter()
            .map(|(pid, sched)| (*pid, sched.preset))
            .collect();
        let mut assigned: Vec<f64> = Vec::new();
        for (pid, preset) in entries {
            let mut secs = self.roll_interval_secs(preset);
            if assigned.iter().any(|&v| (v - secs).abs() < 15.0) {
                let nudge = win_engine::rand_range_u64(18, 55) as f64;
                if secs + nudge <= 1080.0 {
                    secs += nudge;
                } else {
                    secs = (secs - nudge).max(30.0);
                }
            }
            assigned.push(secs);
            self.afk_window_timers.insert(
                pid,
                WindowAfkSchedule {
                    remaining_secs: secs,
                    total_secs: secs,
                    preset,
                },
            );
        }
    }

    fn has_active_afk_windows(&self) -> bool {
        self.instances
            .iter()
            .any(|i| !self.afk_disabled_pids.contains(&i.pid))
    }

    fn next_afk_countdown(&self) -> (f64, f64, Option<String>) {
        if !self.has_active_afk_windows() {
            return (self.anti_afk_target_secs.max(1.0), 0.0, None);
        }
        if self.state.anti_afk_settings.per_window_timers {
            let mut best: Option<(&RunningInstance, &WindowAfkSchedule)> = None;
            for inst in &self.instances {
                if self.afk_disabled_pids.contains(&inst.pid) {
                    continue;
                }
                if let Some(sched) = self.afk_window_timers.get(&inst.pid) {
                    if best
                        .map(|(_, b)| sched.remaining_secs < b.remaining_secs)
                        .unwrap_or(true)
                    {
                        best = Some((inst, sched));
                    }
                }
            }
            if let Some((inst, sched)) = best {
                let total = sched.total_secs.max(1.0);
                let rem = sched.remaining_secs.max(0.0);
                let progress = ((total - rem) / total).clamp(0.0, 1.0);
                let lbl = self.window_short_label(inst);
                return (rem, progress, Some(lbl));
            }
        }
        let total = self.anti_afk_target_secs.max(1.0);
        let rem = (total - self.anti_afk_elapsed).max(0.0);
        let progress = (self.anti_afk_elapsed / total).clamp(0.0, 1.0);
        (rem, progress, None)
    }

    fn trigger_anti_afk(&mut self, manual: bool) {
        self.trigger_anti_afk_for_pids(None, manual);
    }

    fn trigger_anti_afk_for_pids(&mut self, target_pids: Option<Vec<u32>>, manual: bool) {
        if self.anti_afk_in_flight && !self.is_automated() {
            return;
        }
        if target_pids.is_none() {
            self.anti_afk_elapsed = 0.0;
            self.anti_afk_target_secs = self.roll_interval_secs(WindowRangePreset::Global);
        }
        if !self.is_automated() {
            self.refresh_instances_fast();
        }
        let instances: Vec<RunningInstance> = self
            .instances
            .iter()
            .filter(|i| !self.afk_disabled_pids.contains(&i.pid))
            .filter(|i| match &target_pids {
                Some(list) => list.contains(&i.pid),
                None => true,
            })
            .cloned()
            .collect();
        let method = self.state.anti_afk_settings.method;
        let key = self.state.anti_afk_settings.action_key;
        let humanize = self.state.anti_afk_settings.humanize_input;
        let vary_action = self.state.anti_afk_settings.vary_action;
        // When user triggers a manual test, pulse all enabled Roblox windows so they can see it react immediately
        let only_bg = if manual {
            false
        } else {
            self.state.anti_afk_settings.only_background
        };
        let tx = self.worker_tx.clone();

        if self.is_sandboxed() {
            self.anti_afk_pulses_total += 1;
            self.anti_afk_last_pulse_label = format!("Pulso simulado às {}", now_hms());
            self.push_log(
                "Anti-AFK",
                "Pulso de verificação executado com sucesso.",
                false,
            );
            return;
        }

        self.anti_afk_in_flight = true;
        thread::spawn(move || {
            let report = win_engine::send_anti_afk_pulse(
                &instances,
                method,
                key,
                only_bg,
                humanize,
                vary_action,
            );
            let _ = tx.send(WorkerMsg::AntiAfkDone { report, manual });
            macroquad::window::miniquad::window::schedule_update();
        });
    }

    fn poll_worker(&mut self) {
        while let Ok(msg) = self.worker_rx.try_recv() {
            match msg {
                WorkerMsg::AccountValidated { account_id, result } => {
                    if let Some(acc) = self.state.accounts.iter_mut().find(|a| a.id == account_id) {
                        acc.last_checked = now_hms();
                        match result {
                            Ok(info) => {
                                acc.username = info.name.clone();
                                acc.display_name = info.display_name.clone();
                                acc.user_id = info.id;
                                acc.status = AccountStatus::Valid;
                                acc.is_demo = false;
                                let uid = info.id;
                                self.save_if_interactive();
                                self.refresh_avatar_force(uid);
                                self.notify(
                                    &format!("Login validado: @{} (ID {})", info.name, info.id),
                                    false,
                                );
                            }
                            Err(e) => {
                                acc.status = AccountStatus::Expired;
                                self.save_if_interactive();
                                self.notify(&e, true);
                            }
                        }
                    }
                }
                WorkerMsg::WebLoginFinished {
                    group,
                    note,
                    cookie,
                    info,
                    cancelled,
                } => {
                    self.web_login_in_progress = false;
                    self.web_login_cancel_flag = None;
                    let relogin_target = self.relogin_target_account_id.take();
                    let auto_launch_after = self.relogin_auto_launch;
                    self.relogin_auto_launch = false;
                    if cancelled {
                        self.notify("Login pelo site oficial cancelado.", false);
                        continue;
                    }
                    match (cookie, info) {
                        (Some(cookie_val), Ok(user)) => {
                            let existing_idx = self
                                .state
                                .accounts
                                .iter()
                                .position(|a| a.user_id == user.id && !a.is_demo)
                                .or_else(|| {
                                    relogin_target.as_deref().and_then(|tid| {
                                        self.state.accounts.iter().position(|a| a.id == tid)
                                    })
                                });
                            let renewed_idx = if let Some(idx) = existing_idx {
                                let existing = &mut self.state.accounts[idx];
                                existing.user_id = user.id;
                                existing.username = user.name.clone();
                                existing.display_name = user.display_name.clone();
                                existing.cookie_plain = cookie_val;
                                existing.status = AccountStatus::Valid;
                                existing.last_checked = now_hms();
                                if relogin_target.is_none() {
                                    if !note.is_empty() {
                                        existing.note = note;
                                    }
                                    existing.group = group;
                                }
                                existing.selected = true;
                                Some(idx)
                            } else {
                                let id = format!(
                                    "acc-{}-{}",
                                    SystemTime::now()
                                        .duration_since(UNIX_EPOCH)
                                        .unwrap_or_default()
                                        .as_millis(),
                                    user.id
                                );
                                self.state.accounts.insert(
                                    0,
                                    Account {
                                        id,
                                        username: user.name.clone(),
                                        display_name: user.display_name.clone(),
                                        user_id: user.id,
                                        group,
                                        note,
                                        cookie_enc: String::new(),
                                        cookie_plain: cookie_val,
                                        selected: true,
                                        status: AccountStatus::Valid,
                                        custom_fps: None,
                                        anti_afk: true,
                                        last_checked: now_hms(),
                                        is_demo: false,
                                        profile: AccountProfile::default(),
                                    },
                                );
                                Some(0)
                            };
                            self.input_note.clear();
                            self.login_modal_open = false;
                            self.relogin_prompt_account_id = None;
                            self.active_input = None;
                            self.save_if_interactive();
                            self.refresh_avatar_force(user.id);
                            if auto_launch_after {
                                if let Some(idx) = renewed_idx {
                                    self.notify(
                                        &format!(
                                            "Sessão de @{} renovada! Abrindo conta automaticamente...",
                                            user.name
                                        ),
                                        false,
                                    );
                                    self.launch_accounts(vec![idx]);
                                }
                            } else {
                                self.notify(
                                    &format!(
                                        "Conta @{} (ID {}) conectada e salva automaticamente!",
                                        user.name, user.id
                                    ),
                                    false,
                                );
                            }
                        }
                        (_, Err(e)) => {
                            self.notify(&e, true);
                        }
                        (None, _) => {
                            self.notify("Não foi possível obter a sessão do Roblox.", true);
                        }
                    }
                }
                WorkerMsg::LaunchResult {
                    account_id,
                    username,
                    result,
                } => match result {
                    Ok(pid) => {
                        if pid > 0 {
                            self.running_pids.insert(account_id.clone(), pid);
                        }
                        if let Some(acc) = self.state.accounts.iter_mut().find(|a| a.id == account_id)
                        {
                            if pid > 0 {
                                acc.status = AccountStatus::Running;
                            }
                        }
                        self.notify(
                            &format!("Instância aberta para @{} (PID {}).", username, pid),
                            false,
                        );
                        self.refresh_system();
                    }
                    Err(e) => {
                        let e_low = e.to_lowercase();
                        let is_expired = e.contains("401")
                            || e_low.contains("expirad")
                            || e_low.contains("não autorizad")
                            || e_low.contains("cookie");
                        if is_expired {
                            if let Some(acc) =
                                self.state.accounts.iter_mut().find(|a| a.id == account_id)
                            {
                                acc.status = AccountStatus::Expired;
                            }
                            self.save_if_interactive();
                            if !self.is_automated() && self.relogin_prompt_account_id.is_none() {
                                self.relogin_prompt_account_id = Some(account_id.clone());
                            }
                        }
                        self.notify(&format!("@{}: {}", username, e), true);
                    }
                },
                WorkerMsg::AntiAfkDone { report, manual } => {
                    self.anti_afk_in_flight = false;
                    self.anti_afk_pulses_total += 1;
                    self.anti_afk_last_pulse_label = if report.pulsed > 0 {
                        format!("{} — {} janela(s)", now_hms(), report.pulsed)
                    } else if report.skipped_active_fg > 0 {
                        format!("{} — em uso ativo", now_hms())
                    } else {
                        format!("{} — 0 janela(s)", now_hms())
                    };
                    let msg = if report.pulsed > 0 {
                        if report.skipped_active_fg > 0 {
                            format!(
                                "Pulso Anti-AFK enviado para {} janela(s) ({} em uso ativo ignorada).",
                                report.pulsed, report.skipped_active_fg
                            )
                        } else {
                            format!(
                                "Pulso Anti-AFK enviado para {} janela(s) do Roblox.",
                                report.pulsed
                            )
                        }
                    } else if report.skipped_active_fg > 0 {
                        format!(
                            "Ciclo Anti-AFK: {} janela(s) em uso ativo (<10s) — pulo não interrompeu o jogo.",
                            report.skipped_active_fg
                        )
                    } else if report.focus_failed > 0 {
                        format!(
                            "Anti-AFK: não foi possível focar {} janela(s) do Roblox.",
                            report.focus_failed
                        )
                    } else if manual {
                        "Pulso Anti-AFK testado (nenhuma janela Roblox ativa selecionada)."
                            .to_string()
                    } else {
                        "Ciclo Anti-AFK concluído (nenhuma janela Roblox ativa selecionada)."
                            .to_string()
                    };
                    if manual {
                        self.notify(&msg, report.focus_failed > 0 && report.pulsed == 0);
                    } else {
                        self.push_log(
                            "Anti-AFK",
                            &msg,
                            report.focus_failed > 0 && report.pulsed == 0,
                        );
                    }
                }
                WorkerMsg::AvatarLoaded { user_id, bytes } => {
                    if let Some(tex) = decode_circular_avatar_texture(&bytes) {
                        self.avatars.insert(user_id, tex);
                    }
                }
                WorkerMsg::AvatarsRefreshDone {
                    updated,
                    total,
                    notify_user,
                } => {
                    self.avatar_refresh_in_flight = false;
                    if notify_user {
                        let msg = if updated > 0 {
                            format!(
                                "Avatares atualizados ({} alterado(s) de {}).",
                                updated, total
                            )
                        } else {
                            format!(
                                "Todos os {} avatar(es) já estão atualizados!",
                                total
                            )
                        };
                        self.notify(&msg, false);
                    }
                }
                WorkerMsg::UpdateReleasesLoaded { result, manual } => {
                    self.update_checking = false;
                    match result {
                        Ok(rels) => {
                            if let Some(latest) = rels.first() {
                                if updater::is_newer_version(&latest.tag, updater::APP_VERSION) {
                                    self.update_status_text = format!(
                                        "{} disponível (v{})",
                                        latest.tag,
                                        updater::APP_VERSION
                                    );
                                    if manual || self.state.app_settings.auto_update {
                                        self.notify(
                                            &format!(
                                                "Nova versão {} disponível em Configurações -> Atualizações!",
                                                latest.tag
                                            ),
                                            false,
                                        );
                                    }
                                } else {
                                    self.update_status_text =
                                        format!("v{} (Mais recente)", updater::APP_VERSION);
                                    if manual {
                                        self.notify(
                                            &format!(
                                                "Você já está na versão mais recente (v{}).",
                                                updater::APP_VERSION
                                            ),
                                            false,
                                        );
                                    }
                                }
                            } else {
                                self.update_status_text =
                                    format!("v{} (Sem releases no GitHub)", updater::APP_VERSION);
                                if manual {
                                    self.notify(&self.update_status_text.clone(), false);
                                }
                            }
                            self.available_releases = rels;
                        }
                        Err(e) => {
                            self.update_status_text = e.clone();
                            if manual {
                                self.notify(&e, true);
                            }
                        }
                    }
                }
                WorkerMsg::UpdateInstallDone { result } => {
                    self.update_downloading = false;
                    match result {
                        Ok(outcome) => {
                            self.update_status_text = outcome.message.clone();
                            self.notify(&outcome.message, false);
                            if outcome.should_exit {
                                self.pending_update_exit = true;
                            }
                        }
                        Err(e) => {
                            self.update_status_text = e.clone();
                            self.notify(&e, true);
                        }
                    }
                }
                WorkerMsg::SystemScanDone {
                    full,
                    installs,
                    instances,
                    disk_shift_lock,
                    live_xml,
                    force_xml,
                } => {
                    self.scan_in_flight = false;
                    if let Some(list) = installs {
                        self.installs = list;
                        if let Some(ref lv) = self.latest_roblox_version {
                            if let Some(pos) = self
                                .installs
                                .iter()
                                .position(|i| i.version_name.eq_ignore_ascii_case(lv))
                            {
                                if pos > 0 {
                                    let matched = self.installs.remove(pos);
                                    self.installs.insert(0, matched);
                                }
                            }
                        }
                    }
                    if let Some(sl) = disk_shift_lock {
                        self.disk_shift_lock = sl;
                    }
                    if let Some(live) = live_xml {
                        self.apply_live_xml_settings(live, force_xml);
                    }
                    let _ = full;
                    self.apply_scanned_instances(instances);
                }
                WorkerMsg::RobloxVersionChecked(latest) => {
                    if let Some(ref lv) = latest {
                        if let Some(pos) = self
                            .installs
                            .iter()
                            .position(|i| i.version_name.eq_ignore_ascii_case(lv))
                        {
                            if pos > 0 {
                                let matched = self.installs.remove(pos);
                                self.installs.insert(0, matched);
                            }
                        }
                    }
                    self.latest_roblox_version = latest;
                }
                WorkerMsg::RobloxClientUpdateDone {
                    result,
                    latest_version,
                } => {
                    self.roblox_client_updating = false;
                    if latest_version.is_some() {
                        self.latest_roblox_version = latest_version;
                    }
                    match result {
                        Ok(mut list) => {
                            if let Some(ref lv) = self.latest_roblox_version {
                                if let Some(pos) = list
                                    .iter()
                                    .position(|i| i.version_name.eq_ignore_ascii_case(lv))
                                {
                                    if pos > 0 {
                                        let matched = list.remove(pos);
                                        list.insert(0, matched);
                                    }
                                }
                            }
                            if !list.is_empty() {
                                self.installs = list;
                                let _ = roblox_config::save_fastflags_only(
                                    &self.installs,
                                    &self.state.roblox_settings,
                                    &self.state.fps_settings,
                                );
                            }
                            let ver_s = self
                                .installs
                                .first()
                                .map(|i| i.version_name.as_str())
                                .unwrap_or("atualizado");
                            self.notify(
                                &format!("Cliente Roblox atualizado com sucesso ({})!", ver_s),
                                false,
                            );
                        }
                        Err(e) => self.notify(&e, true),
                    }
                }
                WorkerMsg::Notify { message, is_error } => {
                    self.notify(&message, is_error);
                }
            }
        }
    }

    fn update_timers(&mut self, _dt: f64) {
        self.poll_worker();

        // Use real monotonic wall-clock time so minimizing or background throttling never stalls Anti-AFK
        let now_inst = Instant::now();
        let real_dt = now_inst
            .duration_since(self.last_wall_tick)
            .as_secs_f64()
            .min(60.0);
        self.last_wall_tick = now_inst;

        let now = get_time();
        if !self.is_sandboxed() {
            // Always keep running Roblox windows detected (required for Performance HUD,
            // Multi-Instance tracker, resolution auto-resize, and Anti-AFK) even if
            // Anti-AFK's external-window auto-include toggle is off!
            let fast_scan_interval = if !self.pending_launch_links.is_empty() {
                1.5
            } else if self.instances.is_empty() {
                3.0
            } else {
                2.5
            };
            if now - self.last_full_scan_time >= 60.0 {
                self.spawn_system_scan(true, false);
            } else if now - self.last_scan_time >= fast_scan_interval {
                self.spawn_system_scan(false, false);
            }
            if !self.avatar_refresh_in_flight && now - self.last_avatar_refresh_time >= 600.0 {
                self.refresh_all_avatars(false);
            }
        }

        if self.active_tab == Tab::FpsLimiter && now - self.last_fps_sample_time >= 0.45 {
            self.last_fps_sample_time = now;
            let target = if self.state.fps_settings.enabled {
                self.state.fps_settings.target_fps.min(240) as f32
            } else {
                180.0
            };
            let wobble = ((now * 2.3).sin() * 1.8 + (now * 5.1).cos() * 0.9) as f32;
            self.fps_history.push((target + wobble).max(10.0));
            if self.fps_history.len() > 48 {
                self.fps_history.remove(0);
            }
        }

        if self.active_tab == Tab::PerfMonitor && now - self.last_perf_sample_time >= 0.95 {
            self.last_perf_sample_time = now;
            let snap = self.perf_engine.snapshot();
            self.cpu_history.push(snap.cpu_pct.clamp(0.0, 100.0));
            if self.cpu_history.len() > 36 {
                self.cpu_history.remove(0);
            }
            let g = snap.gpu_pct.unwrap_or(0.0).clamp(0.0, 100.0);
            self.gpu_history.push(g);
            if self.gpu_history.len() > 36 {
                self.gpu_history.remove(0);
            }
        }

        self.sync_perf_monitor(false);

        if self.state.anti_afk_settings.enabled && !self.anti_afk_in_flight {
            let has_enabled_windows = self.has_active_afk_windows();
            if !has_enabled_windows {
                // Never tick down Anti-AFK when no Roblox window is active
                self.anti_afk_elapsed = 0.0;
            } else if self.state.anti_afk_settings.per_window_timers {
                self.ensure_window_timers();
                let mut due_pids: Vec<u32> = Vec::new();
                for inst in &self.instances {
                    if self.afk_disabled_pids.contains(&inst.pid) {
                        continue;
                    }
                    if let Some(sched) = self.afk_window_timers.get_mut(&inst.pid) {
                        sched.remaining_secs -= real_dt;
                        if sched.remaining_secs <= 0.0 {
                            due_pids.push(inst.pid);
                        }
                    }
                }
                if !due_pids.is_empty() {
                    // Re-roll fresh independent random timers for each window that just fired
                    for &pid in &due_pids {
                        let preset = self
                            .afk_window_timers
                            .get(&pid)
                            .map(|s| s.preset)
                            .unwrap_or(WindowRangePreset::Global);
                        let next_secs = self.roll_interval_secs(preset);
                        if let Some(sched) = self.afk_window_timers.get_mut(&pid) {
                            sched.total_secs = next_secs;
                            sched.remaining_secs = next_secs;
                        }
                    }
                    self.trigger_anti_afk_for_pids(Some(due_pids), false);
                }
            } else {
                self.anti_afk_elapsed += real_dt;
                let target_secs = self.anti_afk_target_secs.max(30.0);
                if self.anti_afk_elapsed >= target_secs {
                    self.trigger_anti_afk(false);
                }
            }
        }
    }

    fn handle_shortcuts(&mut self) {
        if is_key_pressed(KeyCode::Escape) {
            if self.active_input.is_some() {
                self.active_input = None;
            } else if self.relogin_prompt_account_id.is_some() {
                self.relogin_prompt_account_id = None;
            } else if self.profile_picker_account_id.is_some() {
                self.profile_picker_account_id = None;
            } else if self.sensor_picker_open {
                self.sensor_picker_open = false;
            } else if self.config_modal_account_id.is_some() {
                self.config_modal_account_id = None;
                self.config_modal_scroll = 0.0;
            } else if self.login_modal_open && !self.web_login_in_progress {
                self.login_modal_open = false;
            }
        }
        if is_key_pressed(KeyCode::F5) {
            self.refresh_system();
            self.refresh_all_avatars(false);
            self.notify("Instâncias, configurações e avatares atualizados.", false);
        }
        if self.f8_pending.swap(false, Ordering::Relaxed) {
            self.trigger_anti_afk(true);
        }
        if self.active_input.is_none()
            && !self.login_modal_open
            && self.config_modal_account_id.is_none()
            && self.profile_picker_account_id.is_none()
            && self.relogin_prompt_account_id.is_none()
            && !self.sensor_picker_open
        {
            let prev_tab = self.active_tab;
            if is_key_pressed(KeyCode::Key1) {
                self.active_tab = Tab::Accounts;
            } else if is_key_pressed(KeyCode::Key2) {
                self.active_tab = Tab::MultiInstance;
            } else if is_key_pressed(KeyCode::Key3) {
                self.active_tab = Tab::FpsLimiter;
            } else if is_key_pressed(KeyCode::Key4) {
                self.active_tab = Tab::RobloxConfig;
            } else if is_key_pressed(KeyCode::Key5) {
                self.active_tab = Tab::AntiAfk;
            } else if is_key_pressed(KeyCode::Key6) {
                self.active_tab = Tab::PerfMonitor;
            } else if is_key_pressed(KeyCode::Key7) {
                self.active_tab = Tab::AppSettings;
            }
            if self.active_tab != prev_tab {
                self.tab_scroll = 0.0;
                if self.active_tab == Tab::RobloxConfig {
                    self.spawn_system_scan(false, true);
                }
                macroquad::window::miniquad::window::schedule_update();
            }
        }
    }

    fn draw(&mut self, fonts: &UiFonts) {
        self.hud_items_drawn = 0;
        clear_background(Theme::BG_APP);

        let raw_w = screen_width().max(1.0);
        let raw_h = screen_height().max(1.0);
        let ui_scale = (raw_w / 460.0).min(raw_h / 500.0).min(1.0).max(0.45);
        let w = raw_w / ui_scale;
        let h = raw_h / ui_scale;

        if (ui_scale - 1.0).abs() > 0.001 {
            set_camera(&Camera2D {
                zoom: vec2(2.0 / w, 2.0 / h),
                target: vec2(w * 0.5, h * 0.5),
                ..Default::default()
            });
        } else {
            set_default_camera();
        }

        let slim_sidebar = w < 860.0;
        let sidebar_w = if slim_sidebar { 64.0 } else { 220.0 };
        let topbar_h = 56.0;

        let clip_text = if is_key_down(KeyCode::LeftControl) && is_key_pressed(KeyCode::V) {
            win_engine::clipboard_get_text()
        } else {
            None
        };
        let mut real_ui = UiState::capture(self.active_input.clone(), get_time(), ui_scale);

        // When any modal is open, background UI receives blocked/inert clicks
        let any_modal_open = self.login_modal_open
            || self.config_modal_account_id.is_some()
            || self.profile_picker_account_id.is_some()
            || self.relogin_prompt_account_id.is_some()
            || self.sensor_picker_open;
        let mut bg_ui = if any_modal_open {
            UiState {
                mouse: vec2(-9999.0, -9999.0),
                clicked: false,
                mouse_down: false,
                active_input: None,
                typed_chars: Vec::new(),
                backspace: false,
                paste_requested: false,
                clear_requested: false,
                scroll_delta: 0.0,
                time: real_ui.time,
                scale: real_ui.scale,
            }
        } else {
            UiState {
                mouse: real_ui.mouse,
                clicked: real_ui.clicked,
                mouse_down: real_ui.mouse_down,
                active_input: real_ui.active_input.clone(),
                typed_chars: real_ui.typed_chars.clone(),
                backspace: real_ui.backspace,
                paste_requested: real_ui.paste_requested,
                clear_requested: real_ui.clear_requested,
                scroll_delta: real_ui.scroll_delta,
                time: real_ui.time,
                scale: real_ui.scale,
            }
        };

        // Main Content Area (drawn first so scrolled content slides cleanly behind top bar & sidebar)
        let pad_x = if slim_sidebar { 12.0 } else { 20.0 };
        let pad_y = if slim_sidebar { 12.0 } else { 18.0 };
        let content_view = Rect::new(
            sidebar_w + pad_x,
            topbar_h + pad_y,
            (w - sidebar_w - pad_x * 2.0).max(200.0),
            (h - topbar_h - pad_y * 2.0).max(200.0),
        );

        // Ignore mouse clicks in content area when pointer is actually over topbar or sidebar
        let mut content_ui = if bg_ui.mouse.y < topbar_h || bg_ui.mouse.x < sidebar_w {
            UiState {
                mouse: vec2(-9999.0, -9999.0),
                clicked: false,
                mouse_down: false,
                active_input: bg_ui.active_input.clone(),
                typed_chars: bg_ui.typed_chars.clone(),
                backspace: bg_ui.backspace,
                paste_requested: bg_ui.paste_requested,
                clear_requested: bg_ui.clear_requested,
                scroll_delta: 0.0,
                time: bg_ui.time,
                scale: bg_ui.scale,
            }
        } else {
            UiState {
                mouse: bg_ui.mouse,
                clicked: bg_ui.clicked,
                mouse_down: bg_ui.mouse_down,
                active_input: bg_ui.active_input.clone(),
                typed_chars: bg_ui.typed_chars.clone(),
                backspace: bg_ui.backspace,
                paste_requested: bg_ui.paste_requested,
                clear_requested: bg_ui.clear_requested,
                scroll_delta: bg_ui.scroll_delta,
                time: bg_ui.time,
                scale: bg_ui.scale,
            }
        };

        begin_clip(
            Rect::new(sidebar_w, topbar_h, (w - sidebar_w).max(1.0), (h - topbar_h).max(1.0)),
            ui_scale,
        );
        let total_content_h = match self.active_tab {
            Tab::Accounts => {
                self.draw_accounts_tab(&mut content_ui, fonts, content_view, clip_text.as_deref());
                content_view.h
            }
            Tab::MultiInstance => {
                let scrolled = Rect::new(
                    content_view.x,
                    content_view.y - self.tab_scroll,
                    content_view.w,
                    content_view.h,
                );
                self.draw_multi_instance_tab(&mut content_ui, fonts, scrolled)
            }
            Tab::FpsLimiter => {
                let scrolled = Rect::new(
                    content_view.x,
                    content_view.y - self.tab_scroll,
                    content_view.w,
                    content_view.h,
                );
                self.draw_fps_tab(&mut content_ui, fonts, scrolled, clip_text.as_deref())
            }
            Tab::RobloxConfig => {
                let scrolled = Rect::new(
                    content_view.x,
                    content_view.y - self.tab_scroll,
                    content_view.w,
                    content_view.h,
                );
                self.draw_roblox_config_tab(&mut content_ui, fonts, scrolled, clip_text.as_deref())
            }
            Tab::AntiAfk => {
                let scrolled = Rect::new(
                    content_view.x,
                    content_view.y - self.tab_scroll,
                    content_view.w,
                    content_view.h,
                );
                self.draw_anti_afk_tab(&mut content_ui, fonts, scrolled)
            }
            Tab::PerfMonitor => {
                let scrolled = Rect::new(
                    content_view.x,
                    content_view.y - self.tab_scroll,
                    content_view.w,
                    content_view.h,
                );
                self.draw_perf_monitor_tab(&mut content_ui, fonts, scrolled, clip_text.as_deref())
            }
            Tab::AppSettings => {
                let scrolled = Rect::new(
                    content_view.x,
                    content_view.y - self.tab_scroll,
                    content_view.w,
                    content_view.h,
                );
                self.draw_app_settings_tab(&mut content_ui, fonts, scrolled, clip_text.as_deref())
            }
        };
        end_clip();

        if self.active_tab != Tab::Accounts {
            let max_tab_scroll = (total_content_h - content_view.h).max(0.0);
            if content_ui.hovered(content_view) && content_ui.scroll_delta.abs() > 0.001 {
                self.tab_scroll = (self.tab_scroll - content_ui.scroll_delta * 56.0)
                    .clamp(0.0, max_tab_scroll);
            } else {
                self.tab_scroll = self.tab_scroll.min(max_tab_scroll);
            }

            // Visible + draggable vertical scrollbar whenever content exceeds the viewport
            if max_tab_scroll > 1.0 {
                let sb_w = 8.0;
                let sb_x = (content_view.x + content_view.w + 4.0).min(w - sb_w - 3.0);
                let track_r = Rect::new(sb_x, content_view.y, sb_w, content_view.h);
                let visible_ratio = (content_view.h / total_content_h.max(1.0)).clamp(0.08, 1.0);
                let thumb_h = (track_r.h * visible_ratio).max(34.0).min(track_r.h);
                let scroll_frac = (self.tab_scroll / max_tab_scroll).clamp(0.0, 1.0);
                let thumb_y = track_r.y + scroll_frac * (track_r.h - thumb_h);
                let thumb_r = Rect::new(track_r.x, thumb_y, track_r.w, thumb_h);
                let hit_r = Rect::new(track_r.x - 6.0, track_r.y, track_r.w + 12.0, track_r.h);

                if !bg_ui.mouse_down {
                    self.tab_scrollbar_dragging = false;
                } else if bg_ui.clicked && bg_ui.hovered(hit_r) {
                    self.tab_scrollbar_dragging = true;
                }
                if self.tab_scrollbar_dragging {
                    let denom = (track_r.h - thumb_h).max(1.0);
                    let frac = ((bg_ui.mouse.y - track_r.y - thumb_h * 0.5) / denom).clamp(0.0, 1.0);
                    self.tab_scroll = frac * max_tab_scroll;
                }

                let sb_hov = self.tab_scrollbar_dragging || bg_ui.hovered(hit_r);
                draw_rounded_rect(track_r, 4.0, Color::new(0.10, 0.14, 0.22, 0.65));
                let thumb_col = if self.tab_scrollbar_dragging {
                    Theme::CYAN
                } else if sb_hov {
                    Theme::mix(Theme::TEXT_MUTED, Theme::CYAN, 0.55)
                } else {
                    Color::new(0.32, 0.42, 0.58, 0.80)
                };
                let final_frac = (self.tab_scroll / max_tab_scroll).clamp(0.0, 1.0);
                let final_thumb_y = track_r.y + final_frac * (track_r.h - thumb_h);
                draw_rounded_rect(
                    Rect::new(thumb_r.x, final_thumb_y, thumb_r.w, thumb_r.h),
                    4.0,
                    thumb_col,
                );
            } else {
                self.tab_scrollbar_dragging = false;
            }
        } else {
            self.tab_scrollbar_dragging = false;
        }
        bg_ui.active_input = content_ui.active_input;

        // Sidebar background (drawn over scrolled content)
        draw_rectangle(0.0, 0.0, sidebar_w, h, Theme::BG_SIDEBAR);
        draw_line(sidebar_w, 0.0, sidebar_w, h, 1.0, Theme::BORDER);

        // Brand Header
        if slim_sidebar {
            draw_brand_icon(16.0, 12.0, 32.0);
            draw_line(10.0, 56.0, sidebar_w - 10.0, 56.0, 1.0, Theme::BORDER);
        } else {
            draw_brand_icon(18.0, 14.0, 32.0);
            fonts.text("RbxMulti", 60.0, 30.0, 20, Theme::TEXT_PRIMARY, true);
            fonts.text(
                "Gerenciador Multi-Instância",
                60.0,
                46.0,
                12,
                Theme::TEXT_MUTED,
                false,
            );
            draw_line(14.0, 62.0, sidebar_w - 14.0, 62.0, 1.0, Theme::BORDER);
        }

        // Sidebar Navigation Tabs
        let mut nav_y = if slim_sidebar { 70.0 } else { 78.0 };
        let mut hovered_tab_tooltip: Option<(f32, &'static str)> = None;
        for tab in Tab::all() {
            let r = if slim_sidebar {
                Rect::new(10.0, nav_y, sidebar_w - 20.0, 42.0)
            } else {
                Rect::new(12.0, nav_y, sidebar_w - 24.0, 42.0)
            };
            let active = self.active_tab == tab;
            let hov = bg_ui.hovered(r);

            if active {
                draw_rounded_rect(r, 8.0, Theme::mix(Theme::BG_SIDEBAR, Theme::CYAN, 0.16));
                draw_rounded_rect(Rect::new(r.x, r.y + 8.0, 3.5, r.h - 16.0), 2.0, Theme::CYAN);
            } else if hov {
                draw_rounded_rect(r, 8.0, Theme::BG_CARD);
            }

            if slim_sidebar {
                let badge_r = Rect::new(r.x + (r.w - 28.0) * 0.5, r.y + 7.0, 28.0, 28.0);
                let badge_bg = if active {
                    Theme::CYAN
                } else {
                    Theme::BG_CARD_ALT
                };
                let icon_col = if active {
                    Theme::BG_APP
                } else if hov {
                    Theme::TEXT_PRIMARY
                } else {
                    Theme::TEXT_SECONDARY
                };
                draw_rounded_rect(badge_r, 7.0, badge_bg);
                fonts.draw_tab_icon(tab, badge_r, icon_col);
                if hov {
                    hovered_tab_tooltip = Some((r.y + 8.0, tab.label()));
                }
            } else {
                let badge_r = Rect::new(r.x + 11.0, r.y + 9.0, 24.0, 24.0);
                let badge_bg = if active {
                    Theme::CYAN
                } else {
                    Theme::BG_CARD_ALT
                };
                let icon_col = if active {
                    Theme::BG_APP
                } else if hov {
                    Theme::TEXT_PRIMARY
                } else {
                    Theme::TEXT_SECONDARY
                };
                draw_rounded_rect(badge_r, 6.0, badge_bg);
                fonts.draw_tab_icon(tab, badge_r, icon_col);

                fonts.text(
                    tab.label(),
                    r.x + 44.0,
                    r.y + 26.0,
                    15,
                    if active {
                        Theme::TEXT_PRIMARY
                    } else {
                        Theme::TEXT_SECONDARY
                    },
                    active,
                );
            }

            if hov && bg_ui.clicked {
                self.active_tab = tab;
                self.tab_scroll = 0.0;
                bg_ui.active_input = None;
                if tab == Tab::RobloxConfig {
                    self.spawn_system_scan(false, true);
                }
                macroquad::window::miniquad::window::schedule_update();
            }
            self.hud_items_drawn += 1;
            nav_y += 50.0;
        }

        // Sidebar bottom summary card
        if slim_sidebar {
            let foot_r = Rect::new(10.0, h - 62.0, sidebar_w - 20.0, 48.0);
            draw_card(foot_r, Theme::BG_CARD, Theme::BORDER);
            let cnt = format!("{}", self.state.accounts.len());
            let cm = fonts.measure(&cnt, 16, true);
            fonts.text(
                &cnt,
                foot_r.x + (foot_r.w - cm.width) * 0.5,
                foot_r.y + 22.0,
                16,
                Theme::CYAN,
                true,
            );
            let sub = "contas";
            let sm = fonts.measure(sub, 10, false);
            fonts.text(
                sub,
                foot_r.x + (foot_r.w - sm.width) * 0.5,
                foot_r.y + 39.0,
                10,
                Theme::TEXT_MUTED,
                false,
            );
            self.hud_items_drawn += 1;
        } else {
            let foot_r = Rect::new(12.0, h - 134.0, sidebar_w - 24.0, 120.0);
            draw_card(foot_r, Theme::BG_CARD, Theme::BORDER);
            fonts.text(
                "RESUMO DO SISTEMA",
                foot_r.x + 12.0,
                foot_r.y + 22.0,
                11,
                Theme::TEXT_MUTED,
                true,
            );
            let roblox_ver = self
                .installs
                .first()
                .map(|i| truncate_for_width(fonts, &i.version_name, foot_r.w - 24.0, 12))
                .unwrap_or_else(|| "Não detectado".to_string());
            fonts.text(
                "Cliente Roblox:",
                foot_r.x + 12.0,
                foot_r.y + 44.0,
                12,
                Theme::TEXT_SECONDARY,
                false,
            );
            fonts.text(
                &roblox_ver,
                foot_r.x + 12.0,
                foot_r.y + 60.0,
                12,
                Theme::CYAN,
                true,
            );
            fonts.text(
                &format!("Contas salvas: {}", self.state.accounts.len()),
                foot_r.x + 12.0,
                foot_r.y + 82.0,
                12,
                Theme::TEXT_SECONDARY,
                false,
            );
            fonts.text(
                "Atalhos: 1-7 Abas | F5 | F8",
                foot_r.x + 12.0,
                foot_r.y + 104.0,
                11,
                Theme::TEXT_MUTED,
                false,
            );
            self.hud_items_drawn += 1;
        }

        // Top HUD Status Bar (drawn over scrolled content)
        draw_rectangle(sidebar_w, 0.0, w - sidebar_w, topbar_h, Theme::BG_TOPBAR);
        draw_line(sidebar_w, topbar_h, w, topbar_h, 1.0, Theme::BORDER);

        let ref_w = if w >= 660.0 { 118.0 } else { 48.0 };
        let ref_lbl = if w >= 660.0 { "Atualizar (F5)" } else { "F5" };
        let ref_btn = Rect::new(w - ref_w - 12.0, 12.0, ref_w, 32.0);
        if button(&bg_ui, fonts, ref_btn, ref_lbl, Theme::CYAN, false) {
            self.refresh_system();
            self.refresh_all_avatars(false);
            self.notify("Sistema e avatares atualizados.", false);
        }

        let tray_w = if w >= 780.0 { 82.0 } else { 0.0 };
        if tray_w > 0.0 {
            let tray_btn = Rect::new(ref_btn.x - tray_w - 8.0, 12.0, tray_w, 32.0);
            if button(&bg_ui, fonts, tray_btn, "Bandeja", Theme::TEXT_SECONDARY, false) {
                if !self.is_automated() {
                    win_engine::hide_own_window_to_tray();
                }
            }
        }

        let max_pill_x = if tray_w > 0.0 {
            ref_btn.x - tray_w - 18.0
        } else {
            ref_btn.x - 10.0
        };
        let short_pills = w < 940.0;
        let mut px = sidebar_w + 14.0;
        let py = 16.0;

        let mutex_txt = if short_pills {
            if self.mutex_lock.is_active() {
                "Multi: ON"
            } else {
                "Multi: OFF"
            }
        } else if self.mutex_lock.is_active() {
            "Multi-Instância: ATIVO"
        } else {
            "Multi-Instância: OFF"
        };
        let mutex_bg = if self.mutex_lock.is_active() {
            Theme::mix(Theme::BG_TOPBAR, Theme::EMERALD, 0.20)
        } else {
            Theme::mix(Theme::BG_TOPBAR, Theme::ROSE, 0.20)
        };
        let mutex_fg = if self.mutex_lock.is_active() {
            Theme::EMERALD
        } else {
            Theme::ROSE
        };
        let est1 = fonts.measure(mutex_txt, 13, true).width + 18.0;
        if px + est1 <= max_pill_x {
            let pw1 = draw_pill(fonts, px, py, mutex_txt, mutex_bg, mutex_fg, 13);
            if bg_ui.hovered(Rect::new(px, py, pw1, 24.0)) && bg_ui.clicked {
                if self.mutex_lock.is_active() {
                    self.mutex_lock.disable();
                    self.state.launch_settings.auto_enable_mutex = false;
                    self.save_if_interactive();
                    self.notify("Multi-Instância desativada.", false);
                } else {
                    let res = if self.cli.demo_mode {
                        self.mutex_lock.enable_simulated()
                    } else {
                        self.mutex_lock.enable()
                    };
                    match res {
                        Ok(msg) => {
                            self.state.launch_settings.auto_enable_mutex = true;
                            self.save_if_interactive();
                            self.notify(&msg, false);
                        }
                        Err(e) => self.notify(&e, true),
                    }
                }
            }
            px += pw1 + 8.0;
        }
        self.hud_items_drawn += 1;

        let inst_txt = if short_pills {
            format!("Inst: {}", self.instances.len())
        } else {
            format!("Instâncias: {} abertas", self.instances.len())
        };
        let est2 = fonts.measure(&inst_txt, 13, true).width + 18.0;
        if px + est2 <= max_pill_x {
            let pw2 = draw_pill(
                fonts,
                px,
                py,
                &inst_txt,
                Theme::mix(Theme::BG_TOPBAR, Theme::CYAN, 0.18),
                Theme::CYAN,
                13,
            );
            px += pw2 + 8.0;
        }
        self.hud_items_drawn += 1;

        let fps_txt = if !self.state.fps_settings.enabled {
            if short_pills { "FPS: Auto".to_string() } else { "FPS: Padrão".to_string() }
        } else if self.state.fps_settings.target_fps >= 999 {
            "FPS: Max".to_string()
        } else if short_pills {
            format!("{} FPS", self.state.fps_settings.target_fps)
        } else {
            format!("FPS: {} alvo", self.state.fps_settings.target_fps)
        };
        let est3 = fonts.measure(&fps_txt, 13, true).width + 18.0;
        if px + est3 <= max_pill_x {
            let pw3 = draw_pill(
                fonts,
                px,
                py,
                &fps_txt,
                Theme::mix(Theme::BG_TOPBAR, Theme::INDIGO, 0.22),
                Color::new(0.65, 0.70, 1.0, 1.0),
                13,
            );
            px += pw3 + 8.0;
        }
        self.hud_items_drawn += 1;

        let has_afk_wins = self.has_active_afk_windows();
        let (rem_f, _, _) = self.next_afk_countdown();
        let rem = rem_f as u32;
        let afk_txt = if !self.state.anti_afk_settings.enabled {
            if short_pills {
                "AFK: OFF".to_string()
            } else {
                "Anti-AFK: OFF".to_string()
            }
        } else if !has_afk_wins {
            if short_pills {
                "AFK: Aguard.".to_string()
            } else {
                "Anti-AFK: Aguardando".to_string()
            }
        } else if short_pills {
            format!("AFK {:02}:{:02}", rem / 60, rem % 60)
        } else {
            format!("Anti-AFK: {:02}:{:02}", rem / 60, rem % 60)
        };
        let afk_bg = if self.state.anti_afk_settings.enabled && has_afk_wins {
            Theme::mix(Theme::BG_TOPBAR, Theme::AMBER, 0.20)
        } else if self.state.anti_afk_settings.enabled {
            Theme::mix(Theme::BG_TOPBAR, Theme::AMBER, 0.09)
        } else {
            Theme::BG_CARD_ALT
        };
        let afk_fg = if self.state.anti_afk_settings.enabled && has_afk_wins {
            Theme::AMBER
        } else if self.state.anti_afk_settings.enabled {
            Theme::TEXT_SECONDARY
        } else {
            Theme::TEXT_MUTED
        };
        let est4 = fonts.measure(&afk_txt, 13, true).width + 18.0;
        if px + est4 <= max_pill_x {
            let _pw4 = draw_pill(fonts, px, py, &afk_txt, afk_bg, afk_fg, 13);
        }
        self.hud_items_drawn += 1;

        // Slim sidebar hover tooltip
        if let Some((ty, label)) = hovered_tab_tooltip {
            let m = fonts.measure(label, 13, true);
            let tr = Rect::new(sidebar_w + 6.0, ty, m.width + 20.0, 26.0);
            draw_card(tr, Theme::BG_CARD_ALT, Theme::CYAN);
            fonts.text(label, tr.x + 10.0, tr.y + 18.0, 13, Theme::TEXT_PRIMARY, true);
        }

        // Consume the click that just opened a modal on this frame so it never closes immediately or clicks through
        if !any_modal_open
            && (self.login_modal_open
                || self.config_modal_account_id.is_some()
                || self.profile_picker_account_id.is_some()
                || self.relogin_prompt_account_id.is_some()
                || self.sensor_picker_open)
        {
            real_ui.clicked = false;
            real_ui.mouse_down = false;
        }

        // Modal Overlays: Painel de Login, Renovação de Sessão, Seletor de Perfil, Configurações Individuais ou Catálogo de Sensores
        if self.login_modal_open {
            self.draw_login_modal(&mut real_ui, fonts, w, h, clip_text.as_deref());
            self.active_input = real_ui.active_input;
        } else if self.relogin_prompt_account_id.is_some() {
            self.draw_relogin_prompt_modal(&mut real_ui, fonts, w, h);
            self.active_input = real_ui.active_input;
        } else if self.profile_picker_account_id.is_some() {
            self.draw_profile_picker_modal(&mut real_ui, fonts, w, h);
            self.active_input = real_ui.active_input;
        } else if self.config_modal_account_id.is_some() {
            self.draw_account_config_modal(&mut real_ui, fonts, w, h, clip_text.as_deref());
            self.active_input = real_ui.active_input;
        } else if self.sensor_picker_open {
            self.draw_sensor_picker_modal(&mut real_ui, fonts, w, h, clip_text.as_deref());
            self.active_input = real_ui.active_input;
        } else {
            self.active_input = bg_ui.active_input;
        }

        // Toast Notification Overlay
        if let Some(toast) = &self.toast {
            if get_time() < toast.expires_at {
                let m = fonts.measure(&toast.text, 14, true);
                let tw = (m.width + 36.0).min((w - sidebar_w - 28.0).max(180.0));
                let tr = Rect::new(w - tw - 16.0, h - 50.0, tw, 36.0);
                let accent = if toast.is_error {
                    Theme::ROSE
                } else {
                    Theme::EMERALD
                };
                draw_card(tr, Theme::BG_CARD_ALT, accent);
                draw_rounded_rect(
                    Rect::new(tr.x + 8.0, tr.y + 8.0, 4.0, tr.h - 16.0),
                    2.0,
                    accent,
                );
                let shown = truncate_for_width(fonts, &toast.text, tr.w - 28.0, 14);
                fonts.text(
                    &shown,
                    tr.x + 20.0,
                    tr.y + 23.0,
                    14,
                    Theme::TEXT_PRIMARY,
                    true,
                );
                self.hud_items_drawn += 1;
            }
        }
    }

    fn is_afk_profile(name: Option<&str>, prof: &AccountProfile) -> bool {
        if prof.eco_mode {
            return true;
        }
        name.map(|n| n.to_ascii_lowercase().contains("afk"))
            .unwrap_or(false)
    }

    fn apply_volume_zero_on_disk(&mut self) {
        if self.is_sandboxed() {
            return;
        }
        let mut rbx = self.state.roblox_settings.clone();
        rbx.master_volume = 0.0;
        let _ = roblox_config::apply_account_launch_config_selective(
            &self.installs,
            &rbx,
            &self.state.fps_settings,
            false,
            false,
            false,
            true,
            false,
            false,
        );
        self.live_game_xml.master_volume = Some(0.0);
    }

    fn apply_saved_profile_to_account(&mut self, acc_idx: usize, saved: &SavedConfigProfile) {
        let Some(acc) = self.state.accounts.get_mut(acc_idx) else {
            return;
        };
        let keep_place = acc.profile.auto_place_id.clone();
        let mut prof = saved.profile.clone();
        if prof.auto_place_id.trim().is_empty() {
            prof.auto_place_id = keep_place;
        }
        prof.applied_profile_name = Some(saved.name.clone());
        let is_afk = Self::is_afk_profile(Some(&saved.name), &prof);
        if is_afk {
            prof.mute_audio = true;
            prof.override_volume = true;
            prof.master_volume = 0.0;
        }
        let want_mute = prof.mute_audio || prof.eco_mode || prof.master_volume <= 0.01;
        let want_hud = prof.perf_overlay;
        acc.profile = prof;
        acc.custom_fps = saved.custom_fps;
        acc.anti_afk = saved.anti_afk;
        let acc_id = acc.id.clone();
        let acc_uid = acc.user_id;
        let acc_dark = acc.profile.dark_mode;
        let acc_cookie = acc.cookie_plain.clone();
        let eco = acc.profile.eco_mode;
        let low_cpu = acc.profile.low_cpu_mode;
        let eff_res = acc
            .profile
            .effective_resolution(self.state.roblox_settings.resolution);

        if want_hud {
            self.state.perf_settings.enabled = true;
        }

        if !self.is_sandboxed() {
            if want_mute {
                self.apply_volume_zero_on_disk();
            }
            if let Some(&pid) = self.running_pids.get(&acc_id) {
                if want_hud {
                    self.perf_overlay_disabled_pids.remove(&pid);
                } else {
                    self.perf_overlay_pids.remove(&pid);
                }
                let _ = win_engine::apply_process_eco_mode(pid, eco, low_cpu);
                if let Some((rw, rh)) = eff_res.dimensions() {
                    if let Some(inst) = self.instances.iter().find(|i| i.pid == pid) {
                        if win_engine::set_window_resolution(inst.hwnd, rw, rh) {
                            self.resized_pids.insert(pid, (rw, rh));
                        }
                    }
                }
            }
            if acc_uid > 0 {
                let _ = roblox_config::apply_roblox_dark_mode(Some(acc_uid), acc_dark, &[]);
            }
            if acc_cookie.len() >= 20 {
                thread::spawn(move || {
                    let _ = roblox_api::set_user_theme(&acc_cookie, acc_dark);
                });
            }
        }
        self.save_if_interactive();
        self.sync_perf_monitor(true);
    }

    fn draw_profile_picker_modal(&mut self, ui: &mut UiState, fonts: &UiFonts, w: f32, h: f32) {
        let Some(acc_id) = self.profile_picker_account_id.clone() else {
            return;
        };
        let Some(acc_idx) = self.state.accounts.iter().position(|a| a.id == acc_id) else {
            self.profile_picker_account_id = None;
            return;
        };

        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.03, 0.06, 0.78));

        let mw = (w - 40.0).min(540.0).max(330.0);
        let mh = (h - 40.0).min(520.0).max(320.0);
        let mr = Rect::new((w - mw) * 0.5, (h - mh) * 0.5, mw, mh);

        if ui.clicked && !ui.hovered(mr) {
            self.profile_picker_account_id = None;
            return;
        }

        draw_card(mr, Theme::BG_SIDEBAR, Theme::INDIGO);

        let acc_name = self.state.accounts[acc_idx].username.clone();
        let active_prof_name = self.state.accounts[acc_idx]
            .profile
            .applied_profile_name
            .clone();
        let is_eco_active = self.state.accounts[acc_idx].profile.eco_mode;
        let is_global_active = !self.state.accounts[acc_idx].profile.use_custom
            && !is_eco_active
            && self.state.accounts[acc_idx].custom_fps.is_none()
            && active_prof_name.is_none();

        fonts.text(
            &truncate_for_width(
                fonts,
                &format!("Escolher Perfil • @{}", acc_name),
                mr.w - 72.0,
                18,
            ),
            mr.x + 20.0,
            mr.y + 30.0,
            18,
            Theme::TEXT_PRIMARY,
            true,
        );
        fonts.text(
            "Aplica FPS, gráficos, som, sensibilidade, resolução e API nesta conta.",
            mr.x + 20.0,
            mr.y + 49.0,
            12,
            Theme::TEXT_SECONDARY,
            false,
        );
        let close_r = Rect::new(mr.x + mr.w - 44.0, mr.y + 14.0, 28.0, 28.0);
        if button(ui, fonts, close_r, "X", Theme::ROSE, false) {
            self.profile_picker_account_id = None;
            return;
        }
        draw_line(
            mr.x + 16.0,
            mr.y + 62.0,
            mr.x + mr.w - 16.0,
            mr.y + 62.0,
            1.0,
            Theme::BORDER,
        );

        let list_top = mr.y + 72.0;
        let foot_h = 54.0;
        let list_h = (mr.y + mr.h - foot_h - list_top - 6.0).max(120.0);
        let list_r = Rect::new(mr.x + 16.0, list_top, mr.w - 32.0, list_h);

        let custom_count = self.state.saved_config_profiles.len();
        let total_rows = 3 + custom_count + 1;
        let row_h = 52.0;
        let row_gap = 8.0;
        let total_h = (total_rows as f32) * (row_h + row_gap);
        let max_scroll = (total_h - list_h).max(0.0);
        if ui.hovered(list_r) && ui.scroll_delta.abs() > 0.001 {
            self.profile_picker_scroll =
                (self.profile_picker_scroll - ui.scroll_delta * 52.0).clamp(0.0, max_scroll);
        } else {
            self.profile_picker_scroll = self.profile_picker_scroll.min(max_scroll);
        }

        let mut picked_builtin: Option<u8> = None;
        let mut picked_custom: Option<SavedConfigProfile> = None;
        let mut y = list_r.y - self.profile_picker_scroll;

        let builtins: [(u8, &str, &str, Color, bool); 3] = [
            (
                0,
                "Seguir Global (Padrão)",
                "Usa as configurações normais do jogo sem sobrescrever nada",
                Theme::CYAN,
                is_global_active,
            ),
            (
                1,
                "Modo Económico AFK",
                "24 FPS • 480x320 • Gráf 1 • Vulkan • Mudo • EcoQoS",
                Theme::EMERALD,
                is_eco_active,
            ),
            (
                2,
                "Farm Leve (30 FPS)",
                "30 FPS • 640x360 • Gráf 2 • Vulkan • Baixo CPU/GPU",
                Theme::INDIGO,
                active_prof_name.as_deref() == Some("Farm Leve") && !is_eco_active,
            ),
        ];

        for (bid, title, desc, accent, active) in builtins {
            let rr = Rect::new(list_r.x, y, list_r.w, row_h);
            if rr.y + rr.h >= list_r.y && rr.y <= list_r.y + list_r.h {
                draw_card(
                    rr,
                    if active {
                        Theme::mix(Theme::BG_CARD_ALT, accent, 0.16)
                    } else {
                        Theme::BG_CARD
                    },
                    if active { accent } else { Theme::BORDER },
                );
                let btn_r = Rect::new(rr.x + rr.w - 94.0, rr.y + 11.0, 82.0, 30.0);
                let tw = (btn_r.x - rr.x - 20.0).max(100.0);
                fonts.text(
                    &truncate_for_width(fonts, title, tw, 14),
                    rr.x + 12.0,
                    rr.y + 21.0,
                    14,
                    if active { accent } else { Theme::TEXT_PRIMARY },
                    true,
                );
                fonts.text(
                    &truncate_for_width(fonts, desc, tw, 11),
                    rr.x + 12.0,
                    rr.y + 40.0,
                    11,
                    Theme::TEXT_SECONDARY,
                    false,
                );
                if button(
                    ui,
                    fonts,
                    btn_r,
                    if active { "Ativo" } else { "Usar" },
                    accent,
                    active,
                ) {
                    picked_builtin = Some(bid);
                }
            }
            y += row_h + row_gap;
        }

        // Section header for user-created profiles
        if y + 24.0 >= list_r.y && y <= list_r.y + list_r.h {
            fonts.text(
                &format!("MEUS PERFIS CRIADOS ({})", custom_count),
                list_r.x + 4.0,
                y + 16.0,
                11,
                Theme::CYAN,
                true,
            );
        }
        y += 24.0;

        if self.state.saved_config_profiles.is_empty() {
            if y + 32.0 >= list_r.y && y <= list_r.y + list_r.h {
                fonts.text(
                    "Nenhum perfil personalizado ainda. Crie um em '4 Config Roblox -> Perfis de Conta'!",
                    list_r.x + 4.0,
                    y + 16.0,
                    12,
                    Theme::TEXT_MUTED,
                    false,
                );
            }
        } else {
            for sp in &self.state.saved_config_profiles {
                let rr = Rect::new(list_r.x, y, list_r.w, row_h);
                if rr.y + rr.h >= list_r.y && rr.y <= list_r.y + list_r.h {
                    let active = active_prof_name.as_deref() == Some(sp.name.as_str());
                    draw_card(
                        rr,
                        if active {
                            Theme::mix(Theme::BG_CARD_ALT, Theme::CYAN, 0.16)
                        } else {
                            Theme::BG_CARD
                        },
                        if active { Theme::CYAN } else { Theme::BORDER },
                    );
                    let btn_r = Rect::new(rr.x + rr.w - 94.0, rr.y + 11.0, 82.0, 30.0);
                    let tw = (btn_r.x - rr.x - 20.0).max(100.0);
                    fonts.text(
                        &truncate_for_width(fonts, &sp.name, tw, 14),
                        rr.x + 12.0,
                        rr.y + 21.0,
                        14,
                        if active { Theme::CYAN } else { Theme::TEXT_PRIMARY },
                        true,
                    );
                    fonts.text(
                        &truncate_for_width(fonts, &sp.summary(), tw, 11),
                        rr.x + 12.0,
                        rr.y + 40.0,
                        11,
                        Theme::TEXT_SECONDARY,
                        false,
                    );
                    if button(
                        ui,
                        fonts,
                        btn_r,
                        if active { "Ativo" } else { "Aplicar" },
                        Theme::CYAN,
                        active,
                    ) {
                        picked_custom = Some(sp.clone());
                    }
                }
                y += row_h + row_gap;
            }
        }

        let foot_y = mr.y + mr.h - 46.0;
        draw_line(
            mr.x + 16.0,
            foot_y - 8.0,
            mr.x + mr.w - 16.0,
            foot_y - 8.0,
            1.0,
            Theme::BORDER,
        );
        let create_r = Rect::new(mr.x + 16.0, foot_y, 236.0, 32.0);
        if button(
            ui,
            fonts,
            create_r,
            "+ Criar Perfil em Config Roblox",
            Theme::INDIGO,
            false,
        ) {
            self.profile_picker_account_id = None;
            self.active_tab = Tab::RobloxConfig;
            self.config_subtab = ConfigSubTab::ProfileEditor;
            self.tab_scroll = 0.0;
            self.sync_from_live_roblox_xml(true);
        }
        let close_btn = Rect::new(mr.x + mr.w - 110.0, foot_y, 94.0, 32.0);
        if button(ui, fonts, close_btn, "Fechar", Theme::TEXT_SECONDARY, false) {
            self.profile_picker_account_id = None;
        }

        if let Some(bid) = picked_builtin {
            let keep_place = self.state.accounts[acc_idx].profile.auto_place_id.clone();
            let keep_hud = self.state.accounts[acc_idx].profile.perf_overlay;
            let acc_id_sel = self.state.accounts[acc_idx].id.clone();
            match bid {
                0 => {
                    self.state.accounts[acc_idx].profile = AccountProfile::default();
                    self.state.accounts[acc_idx].profile.auto_place_id = keep_place;
                    self.state.accounts[acc_idx].profile.perf_overlay = keep_hud;
                    self.state.accounts[acc_idx].custom_fps = None;
                    if !self.is_sandboxed() {
                        if let Some(&pid) = self.running_pids.get(&acc_id_sel) {
                            let _ = win_engine::apply_process_eco_mode(pid, false, false);
                        }
                    }
                    self.save_if_interactive();
                    self.notify(&format!("@{} voltou ao padrão global.", acc_name), false);
                }
                1 => {
                    self.state.accounts[acc_idx].profile = AccountProfile::eco_afk();
                    self.state.accounts[acc_idx].profile.auto_place_id = keep_place;
                    self.state.accounts[acc_idx].profile.perf_overlay = keep_hud;
                    self.state.accounts[acc_idx].profile.mute_audio = true;
                    self.state.accounts[acc_idx].profile.override_volume = true;
                    self.state.accounts[acc_idx].profile.master_volume = 0.0;
                    self.state.accounts[acc_idx].custom_fps = Some(24);
                    self.state.accounts[acc_idx].anti_afk = true;
                    self.apply_volume_zero_on_disk();
                    if !self.is_sandboxed() {
                        if let Some(&pid) = self.running_pids.get(&acc_id_sel) {
                            let _ = win_engine::apply_process_eco_mode(pid, true, true);
                            if let Some(inst) = self.instances.iter().find(|i| i.pid == pid) {
                                if win_engine::set_window_resolution(inst.hwnd, 480, 320) {
                                    self.resized_pids.insert(pid, (480, 320));
                                }
                            }
                        }
                    }
                    self.save_if_interactive();
                    self.notify(
                        &format!(
                            "Perfil 'Eco AFK' (24 FPS • Vulkan • Volume 0) aplicado em @{}.",
                            acc_name
                        ),
                        false,
                    );
                }
                _ => {
                    self.state.accounts[acc_idx].profile = AccountProfile::light_farm();
                    self.state.accounts[acc_idx].profile.auto_place_id = keep_place;
                    self.state.accounts[acc_idx].profile.perf_overlay = keep_hud;
                    self.state.accounts[acc_idx].custom_fps = Some(30);
                    self.state.accounts[acc_idx].anti_afk = true;
                    if !self.is_sandboxed() {
                        if let Some(&pid) = self.running_pids.get(&acc_id_sel) {
                            let _ = win_engine::apply_process_eco_mode(pid, false, true);
                        }
                    }
                    self.save_if_interactive();
                    self.notify(
                        &format!("Perfil 'Farm Leve' (30 FPS • Vulkan) aplicado em @{}.", acc_name),
                        false,
                    );
                }
            }
            self.profile_picker_account_id = None;
        } else if let Some(sp) = picked_custom {
            self.apply_saved_profile_to_account(acc_idx, &sp);
            self.notify(
                &format!("Perfil '{}' aplicado em @{}!", sp.name, acc_name),
                false,
            );
            self.profile_picker_account_id = None;
        }
    }

    fn draw_relogin_prompt_modal(&mut self, ui: &mut UiState, fonts: &UiFonts, w: f32, h: f32) {
        let Some(acc_id) = self.relogin_prompt_account_id.clone() else {
            return;
        };
        let Some((acc_name, acc_display)) = self
            .state
            .accounts
            .iter()
            .find(|a| a.id == acc_id)
            .map(|a| (a.username.clone(), a.display_name.clone()))
        else {
            self.relogin_prompt_account_id = None;
            return;
        };

        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.03, 0.06, 0.78));

        let mw = (w - 40.0).min(520.0).max(320.0);
        let mh = 278.0;
        let mr = Rect::new((w - mw) * 0.5, (h - mh) * 0.5, mw, mh);

        if ui.clicked && !ui.hovered(mr) {
            self.relogin_prompt_account_id = None;
            return;
        }

        draw_card(mr, Theme::BG_SIDEBAR, Theme::AMBER);

        fonts.text(
            "Sessão Expirada no Roblox",
            mr.x + 22.0,
            mr.y + 32.0,
            19,
            Theme::AMBER,
            true,
        );
        let close_r = Rect::new(mr.x + mr.w - 44.0, mr.y + 14.0, 28.0, 28.0);
        if button(ui, fonts, close_r, "X", Theme::ROSE, false) {
            self.relogin_prompt_account_id = None;
            return;
        }

        let sub = format!("{} (@{}) precisa renovar o login.", acc_display, acc_name);
        fonts.text(
            &truncate_for_width(fonts, &sub, mr.w - 44.0, 14),
            mr.x + 22.0,
            mr.y + 58.0,
            14,
            Theme::TEXT_PRIMARY,
            true,
        );

        let info_r = Rect::new(mr.x + 22.0, mr.y + 74.0, mr.w - 44.0, 108.0);
        draw_card(info_r, Theme::BG_INPUT, Theme::BORDER);
        let iw = info_r.w - 28.0;
        fonts.text(
            &truncate_for_width(
                fonts,
                "Por que isso acontece? O Roblox encerra o cookie antigo ao clicar em 'Sair'",
                iw,
                12,
            ),
            info_r.x + 14.0,
            info_r.y + 24.0,
            12,
            Theme::TEXT_SECONDARY,
            false,
        );
        fonts.text(
            &truncate_for_width(
                fonts,
                "no navegador/app, trocar senha ou por rotação automática de segurança.",
                iw,
                12,
            ),
            info_r.x + 14.0,
            info_r.y + 42.0,
            12,
            Theme::TEXT_SECONDARY,
            false,
        );
        fonts.text(
            &truncate_for_width(
                fonts,
                "Clique abaixo para logar de novo: todas as configurações desta conta",
                iw,
                12,
            ),
            info_r.x + 14.0,
            info_r.y + 68.0,
            12,
            Theme::EMERALD,
            true,
        );
        fonts.text(
            &truncate_for_width(
                fonts,
                "(FPS, resolução, gráficos e Anti-AFK) continuam salvas e o jogo abre só!",
                iw,
                12,
            ),
            info_r.x + 14.0,
            info_r.y + 86.0,
            12,
            Theme::EMERALD,
            true,
        );

        let btn_y = mr.y + mr.h - 56.0;
        let later_w = 88.0;
        let manual_w = 136.0;
        let relog_w = (mr.w - 44.0 - later_w - manual_w - 16.0).max(140.0);

        let relog_r = Rect::new(mr.x + 22.0, btn_y, relog_w, 38.0);
        let manual_r = Rect::new(relog_r.x + relog_w + 8.0, btn_y, manual_w, 38.0);
        let later_r = Rect::new(manual_r.x + manual_w + 8.0, btn_y, later_w, 38.0);

        if button(
            ui,
            fonts,
            relog_r,
            if self.web_login_in_progress {
                "Abrindo login..."
            } else {
                "Renovar Login e Abrir"
            },
            Theme::EMERALD,
            true,
        ) && !self.web_login_in_progress
        {
            self.start_relogin_for_account(acc_id, true);
        } else if button(ui, fonts, manual_r, "Colar Cookie", Theme::CYAN, false) {
            self.relogin_prompt_account_id = None;
            self.relogin_target_account_id = Some(acc_id);
            self.relogin_auto_launch = false;
            self.login_modal_open = true;
            self.login_modal_tab = LoginModalTab::ManualCookie;
            self.input_cookie.clear();
        } else if button(ui, fonts, later_r, "Depois", Theme::TEXT_SECONDARY, false) {
            self.relogin_prompt_account_id = None;
        }
    }

    fn draw_login_modal(
        &mut self,
        ui: &mut UiState,
        fonts: &UiFonts,
        w: f32,
        h: f32,
        clip: Option<&str>,
    ) {
        // Backdrop dim
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.03, 0.06, 0.76));

        let mw = 630.0f32.min(w - 28.0);
        let mh = 436.0f32.min(h - 28.0);
        let mr = Rect::new((w - mw) * 0.5, (h - mh) * 0.5, mw, mh);

        draw_card(mr, Theme::BG_CARD, Theme::CYAN);

        // Header
        let hdr_text_w = (mr.w - 122.0).max(120.0);
        fonts.text(
            &truncate_for_width(fonts, "Conectar Nova Conta Roblox", hdr_text_w, 19),
            mr.x + 22.0,
            mr.y + 32.0,
            19,
            Theme::TEXT_PRIMARY,
            true,
        );
        fonts.text(
            &truncate_for_width(
                fonts,
                "Faça login real no site oficial ou cole o cookie se preferir.",
                hdr_text_w,
                12,
            ),
            mr.x + 22.0,
            mr.y + 52.0,
            12,
            Theme::TEXT_SECONDARY,
            false,
        );

        let close_r = Rect::new(mr.x + mr.w - 94.0, mr.y + 16.0, 76.0, 32.0);
        if button(ui, fonts, close_r, "Fechar", Theme::TEXT_SECONDARY, false) {
            if self.web_login_in_progress {
                self.cancel_official_web_login();
            }
            self.login_modal_open = false;
            ui.active_input = None;
            return;
        }

        // Mode switcher tabs inside modal
        let tab_y = mr.y + 70.0;
        let tab_w = (mr.w - 52.0) * 0.5;
        let is_web = self.login_modal_tab == LoginModalTab::OfficialWeb;
        if button(
            ui,
            fonts,
            Rect::new(mr.x + 22.0, tab_y, tab_w, 36.0),
            "Login Oficial Roblox (Automático)",
            if is_web { Theme::CYAN } else { Theme::TEXT_SECONDARY },
            is_web,
        ) {
            self.login_modal_tab = LoginModalTab::OfficialWeb;
            ui.active_input = None;
        }
        if button(
            ui,
            fonts,
            Rect::new(mr.x + 30.0 + tab_w, tab_y, tab_w, 36.0),
            "Cookie Manual (.ROBLOSECURITY)",
            if !is_web { Theme::CYAN } else { Theme::TEXT_SECONDARY },
            !is_web,
        ) {
            self.login_modal_tab = LoginModalTab::ManualCookie;
            ui.active_input = None;
        }

        draw_line(
            mr.x + 20.0,
            tab_y + 46.0,
            mr.x + mr.w - 20.0,
            tab_y + 46.0,
            1.0,
            Theme::BORDER,
        );

        let body_y = tab_y + 62.0;

        match self.login_modal_tab {
            LoginModalTab::OfficialWeb => {
                // Step 1: Optional Group + Note before signing in
                fonts.text(
                    "Organização da conta (opcional):",
                    mr.x + 22.0,
                    body_y + 12.0,
                    13,
                    Theme::TEXT_SECONDARY,
                    true,
                );
                let grp_r = Rect::new(mr.x + 22.0, body_y + 22.0, 154.0, 36.0);
                let grp_lbl = format!("Grupo: {}", GROUPS[self.input_group_idx % GROUPS.len()]);
                if button(ui, fonts, grp_r, &grp_lbl, Theme::CYAN, false) {
                    self.input_group_idx = (self.input_group_idx + 1) % GROUPS.len();
                }

                text_input(
                    ui,
                    fonts,
                    "modal_note_web",
                    Rect::new(grp_r.x + 164.0, body_y + 22.0, mr.w - 208.0, 36.0),
                    "Observação opcional (ex: Conta principal, Farm...)",
                    &mut self.input_note,
                    false,
                    clip,
                );

                // Info card explaining the automatic capture
                let info_r = Rect::new(mr.x + 22.0, body_y + 72.0, mr.w - 44.0, 134.0);
                draw_card(info_r, Theme::BG_INPUT, Theme::BORDER);
                let iw = (info_r.w - 32.0).max(120.0);
                fonts.text(
                    &truncate_for_width(fonts, "Como funciona o Login Automático:", iw, 14),
                    info_r.x + 16.0,
                    info_r.y + 24.0,
                    14,
                    Theme::CYAN,
                    true,
                );
                fonts.text(
                    &truncate_for_width(
                        fonts,
                        "1. Clique no botão abaixo para abrir a janela oficial do site do Roblox.",
                        iw,
                        13,
                    ),
                    info_r.x + 16.0,
                    info_r.y + 48.0,
                    13,
                    Theme::TEXT_PRIMARY,
                    false,
                );
                fonts.text(
                    &truncate_for_width(
                        fonts,
                        "2. Digite seu e-mail/usuário e senha (e 2FA ou verificação, se pedir).",
                        iw,
                        13,
                    ),
                    info_r.x + 16.0,
                    info_r.y + 70.0,
                    13,
                    Theme::TEXT_PRIMARY,
                    false,
                );
                fonts.text(
                    &truncate_for_width(
                        fonts,
                        "3. Assim que entrar, o ID, nome e cookies são capturados automaticamente!",
                        iw,
                        13,
                    ),
                    info_r.x + 16.0,
                    info_r.y + 92.0,
                    13,
                    Theme::EMERALD,
                    true,
                );
                fonts.text(
                    &truncate_for_width(
                        fonts,
                        "Sessão isolada: adicionar várias contas não desloga o seu navegador normal.",
                        iw,
                        12,
                    ),
                    info_r.x + 16.0,
                    info_r.y + 116.0,
                    12,
                    Theme::TEXT_MUTED,
                    false,
                );

                let cta_y = mr.y + mr.h - 68.0;
                if self.web_login_in_progress {
                    let wait_r = Rect::new(mr.x + 22.0, cta_y, mr.w - 178.0, 44.0);
                    draw_card(
                        wait_r,
                        Theme::mix(Theme::BG_CARD, Theme::AMBER, 0.16),
                        Theme::AMBER,
                    );
                    let dots = match ((ui.time * 2.5) as usize) % 4 {
                        0 => "",
                        1 => ".",
                        2 => "..",
                        _ => "...",
                    };
                    fonts.text(
                        &format!("Aguardando login na janela do Roblox{}", dots),
                        wait_r.x + 16.0,
                        wait_r.y + 27.0,
                        14,
                        Theme::AMBER,
                        true,
                    );
                    let cancel_r = Rect::new(mr.x + mr.w - 146.0, cta_y, 124.0, 44.0);
                    if button(ui, fonts, cancel_r, "Cancelar", Theme::ROSE, false) {
                        self.cancel_official_web_login();
                    }
                } else {
                    let go_r = Rect::new(mr.x + 22.0, cta_y, mr.w - 44.0, 46.0);
                    if button(
                        ui,
                        fonts,
                        go_r,
                        "Abrir Login Real do Roblox (Capturar ID e Cookies)",
                        Theme::EMERALD,
                        true,
                    ) {
                        self.start_official_web_login();
                    }
                }
            }
            LoginModalTab::ManualCookie => {
                fonts.text(
                    "Cookie .ROBLOSECURITY:",
                    mr.x + 22.0,
                    body_y + 12.0,
                    13,
                    Theme::TEXT_SECONDARY,
                    true,
                );
                let cookie_w = mr.w - 232.0;
                text_input(
                    ui,
                    fonts,
                    "modal_cookie_input",
                    Rect::new(mr.x + 22.0, body_y + 22.0, cookie_w, 36.0),
                    "Cole o cookie .ROBLOSECURITY aqui...",
                    &mut self.input_cookie,
                    self.mask_cookie,
                    clip,
                );
                let paste_r = Rect::new(mr.x + 30.0 + cookie_w, body_y + 22.0, 86.0, 36.0);
                if button(ui, fonts, paste_r, "Colar", Theme::CYAN, false) {
                    if let Some(t) = win_engine::clipboard_get_text() {
                        self.input_cookie = roblox_api::sanitize_cookie(&t);
                        self.notify("Cookie colado da área de transferência.", false);
                    } else {
                        self.notify("Área de transferência vazia.", true);
                    }
                }
                let eye_r = Rect::new(paste_r.x + 94.0, body_y + 22.0, 86.0, 36.0);
                if button(
                    ui,
                    fonts,
                    eye_r,
                    if self.mask_cookie { "Mostrar" } else { "Ocultar" },
                    Theme::TEXT_SECONDARY,
                    false,
                ) {
                    self.mask_cookie = !self.mask_cookie;
                }

                let row2_y = body_y + 76.0;
                text_input(
                    ui,
                    fonts,
                    "modal_alias_input",
                    Rect::new(mr.x + 22.0, row2_y, 210.0, 36.0),
                    "Apelido (opcional)",
                    &mut self.input_alias,
                    false,
                    clip,
                );
                let grp_r = Rect::new(mr.x + 240.0, row2_y, 150.0, 36.0);
                let grp_lbl = format!("Grupo: {}", GROUPS[self.input_group_idx % GROUPS.len()]);
                if button(ui, fonts, grp_r, &grp_lbl, Theme::CYAN, false) {
                    self.input_group_idx = (self.input_group_idx + 1) % GROUPS.len();
                }

                text_input(
                    ui,
                    fonts,
                    "modal_note_cookie",
                    Rect::new(mr.x + 22.0, row2_y + 50.0, mr.w - 44.0, 36.0),
                    "Observação / tag (opcional)...",
                    &mut self.input_note,
                    false,
                    clip,
                );

                fonts.text(
                    "Os cookies são salvos localmente com criptografia DPAPI do Windows.",
                    mr.x + 22.0,
                    row2_y + 112.0,
                    12,
                    Theme::TEXT_MUTED,
                    false,
                );

                let cta_y = mr.y + mr.h - 66.0;
                let off_r = Rect::new(mr.x + 22.0, cta_y, 180.0, 42.0);
                let val_r = Rect::new(off_r.x + 192.0, cta_y, mr.w - 236.0, 42.0);
                if button(ui, fonts, off_r, "Salvar Local (Offline)", Theme::TEXT_SECONDARY, false) {
                    self.add_account(false);
                }
                if button(ui, fonts, val_r, "Validar e Entrar na Conta", Theme::EMERALD, true) {
                    self.add_account(true);
                }
            }
        }
        self.hud_items_drawn += 1;
    }

    fn draw_account_config_modal(
        &mut self,
        ui: &mut UiState,
        fonts: &UiFonts,
        w: f32,
        h: f32,
        clip: Option<&str>,
    ) {
        let Some(acc_id) = self.config_modal_account_id.clone() else {
            return;
        };
        let Some(acc_idx) = self.state.accounts.iter().position(|a| a.id == acc_id) else {
            self.config_modal_account_id = None;
            return;
        };

        // Backdrop dim
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.03, 0.06, 0.78));

        let mw = (w - 36.0).min(808.0).max(340.0);
        let mh = (h - 16.0).min(724.0).max(360.0);
        let mr = Rect::new((w - mw) * 0.5, (h - mh) * 0.5, mw, mh);

        if ui.clicked && !ui.hovered(mr) {
            self.config_modal_account_id = None;
            self.config_modal_scroll = 0.0;
            return;
        }

        draw_card(mr, Theme::BG_SIDEBAR, Theme::CYAN);

        let acc_name = self.state.accounts[acc_idx].username.clone();
        let acc_display = self.state.accounts[acc_idx].display_name.clone();
        let is_running = self.running_pids.contains_key(&acc_id);
        let running_pid = self.running_pids.get(&acc_id).copied();

        // Modal Header
        let hdr_title = format!("Configurações da Conta • @{}", acc_name);
        fonts.text(
            &truncate_for_width(fonts, &hdr_title, mr.w - 190.0, 18),
            mr.x + 20.0,
            mr.y + 30.0,
            18,
            Theme::TEXT_PRIMARY,
            true,
        );
        let sub_hdr = format!(
            "{}  •  Aplicado automaticamente ao abrir esta conta",
            acc_display
        );
        fonts.text(
            &truncate_for_width(fonts, &sub_hdr, mr.w - 140.0, 12),
            mr.x + 20.0,
            mr.y + 49.0,
            12,
            Theme::TEXT_SECONDARY,
            false,
        );

        let close_r = Rect::new(mr.x + mr.w - 44.0, mr.y + 14.0, 28.0, 28.0);
        if button(ui, fonts, close_r, "X", Theme::ROSE, false) {
            self.config_modal_account_id = None;
            self.config_modal_scroll = 0.0;
            return;
        }

        let profile_badge = {
            let acc = &self.state.accounts[acc_idx];
            if acc.profile.eco_mode {
                ("ECO AFK", Theme::EMERALD)
            } else if acc.profile.use_custom
                || acc.custom_fps.is_some()
                || acc.profile.resolution != ResolutionPreset::Default
            {
                ("PERSONALIZADO", Theme::CYAN)
            } else {
                ("GLOBAL", Theme::TEXT_MUTED)
            }
        };
        let bw_est = fonts.measure(profile_badge.0, 11, true).width + 20.0;
        draw_pill(
            fonts,
            close_r.x - bw_est - 10.0,
            mr.y + 18.0,
            profile_badge.0,
            Theme::mix(Theme::BG_SIDEBAR, profile_badge.1, 0.22),
            profile_badge.1,
            11,
        );

        draw_line(
            mr.x + 16.0,
            mr.y + 62.0,
            mr.x + mr.w - 16.0,
            mr.y + 62.0,
            1.0,
            Theme::BORDER,
        );

        // Quick Profile Presets Row (3 one-click buttons)
        let pre_y = mr.y + 72.0;
        let pre_gap = 10.0;
        let pre_w = (mr.w - 40.0 - pre_gap * 2.0) / 3.0;
        let p_global_r = Rect::new(mr.x + 20.0, pre_y, pre_w, 36.0);
        let p_eco_r = Rect::new(p_global_r.x + pre_w + pre_gap, pre_y, pre_w, 36.0);
        let p_light_r = Rect::new(p_eco_r.x + pre_w + pre_gap, pre_y, pre_w, 36.0);

        let mut dirty = false;
        let mut dark_toggled = false;
        let mut toast_msg: Option<String> = None;

        {
            let acc = &mut self.state.accounts[acc_idx];
            let is_global = !acc.profile.use_custom && !acc.profile.eco_mode && acc.custom_fps.is_none();
            let is_eco = acc.profile.eco_mode;
            let is_light = acc.profile.use_custom && !acc.profile.eco_mode;

            if button(
                ui,
                fonts,
                p_global_r,
                "Seguir Global",
                if is_global { Theme::CYAN } else { Theme::TEXT_SECONDARY },
                is_global,
            ) {
                acc.profile = AccountProfile::default();
                acc.custom_fps = None;
                self.input_acc_fps.clear();
                self.input_acc_place_id.clear();
                dirty = true;
                toast_msg = Some(format!("@{} voltou para as configurações globais.", acc_name));
            }
            if button(
                ui,
                fonts,
                p_eco_r,
                "Modo Económico AFK",
                if is_eco { Theme::EMERALD } else { Theme::AMBER },
                is_eco,
            ) {
                let keep_place = acc.profile.auto_place_id.clone();
                acc.profile = AccountProfile::eco_afk();
                acc.profile.auto_place_id = keep_place;
                acc.custom_fps = Some(24);
                self.input_acc_fps = "24".to_string();
                acc.anti_afk = true;
                dark_toggled = true;
                dirty = true;
                toast_msg = Some(format!(
                    "Modo Económico AFK ativado em @{} (24 FPS, Vulkan, mínimo CPU/GPU).",
                    acc_name
                ));
            }
            if button(
                ui,
                fonts,
                p_light_r,
                "Farm Leve (30 FPS)",
                if is_light { Theme::INDIGO } else { Theme::TEXT_SECONDARY },
                false,
            ) {
                let keep_place = acc.profile.auto_place_id.clone();
                acc.profile = AccountProfile::light_farm();
                acc.profile.auto_place_id = keep_place;
                acc.custom_fps = Some(30);
                self.input_acc_fps = "30".to_string();
                acc.anti_afk = true;
                dirty = true;
                toast_msg = Some(format!(
                    "Perfil Farm Leve aplicado em @{} (30 FPS, Vulkan, gráficos 2).",
                    acc_name
                ));
            }
        }

        // Info banner
        let banner_y = pre_y + 44.0;
        let is_eco_now = self.state.accounts[acc_idx].profile.eco_mode;
        let eco_res_lbl = self.state.accounts[acc_idx]
            .profile
            .effective_resolution(self.state.roblox_settings.resolution)
            .short_label("480x320");
        let banner_r = Rect::new(mr.x + 20.0, banner_y, mr.w - 40.0, 38.0);
        let banner_accent = if is_eco_now { Theme::EMERALD } else { Theme::CYAN };
        draw_card(
            banner_r,
            Theme::mix(Theme::BG_CARD, banner_accent, 0.12),
            Theme::mix(Theme::BORDER, banner_accent, 0.45),
        );
        let banner_txt = if is_eco_now {
            format!(
                "ECO AFK: {} FPS, Vulkan, Gráf. 1, Voxel, sem sombras/texturas/som, EcoQoS e janela {}.",
                self.state.accounts[acc_idx].custom_fps.unwrap_or(24),
                eco_res_lbl
            )
        } else {
            "Personalize FPS, resolução, gráficos, API, jogo direto e economia só para esta conta."
                .to_string()
        };
        fonts.text(
            &truncate_for_width(fonts, &banner_txt, banner_r.w - 34.0, 12),
            banner_r.x + 11.0,
            banner_r.y + 23.0,
            12,
            if is_eco_now {
                Theme::EMERALD
            } else {
                Theme::TEXT_SECONDARY
            },
            is_eco_now,
        );

        // Body Controls Area
        let body_y = banner_y + 44.0;
        let footer_h = 52.0;
        let body_h = (mr.y + mr.h - footer_h - body_y - 6.0).max(120.0);
        let body_r = Rect::new(mr.x + 20.0, body_y, mr.w - 40.0, body_h);
        let two_col = body_r.w >= 540.0;
        let live_gq = self
            .live_game_xml
            .graphics_quality
            .unwrap_or(self.state.roblox_settings.graphics_quality)
            .clamp(1, 10);
        let live_vol = self
            .live_game_xml
            .master_volume
            .unwrap_or(self.state.roblox_settings.master_volume)
            .clamp(0.0, 1.0);
        let live_sens = self
            .live_game_xml
            .mouse_sensitivity
            .unwrap_or(self.state.roblox_settings.mouse_sensitivity)
            .clamp(0.1, 4.0);

        {
            let acc = &mut self.state.accounts[acc_idx];

            let (left_r, right_r) = if two_col {
                let col_w = (body_r.w - 14.0) * 0.5;
                (
                    Rect::new(body_r.x, body_r.y, col_w, body_r.h),
                    Rect::new(body_r.x + col_w + 14.0, body_r.y, col_w, body_r.h),
                )
            } else {
                let half_h = (body_r.h - 10.0) * 0.5;
                (
                    Rect::new(body_r.x, body_r.y, body_r.w, half_h),
                    Rect::new(body_r.x, body_r.y + half_h + 10.0, body_r.w, half_h),
                )
            };

            // LEFT CARD: FPS + Graphics Quality + Graphics API + CPU/GPU Eco toggles
            draw_card(left_r, Theme::BG_CARD, Theme::BORDER);
            let lx = left_r.x + 14.0;
            let lw = left_r.w - 28.0;
            let mut ly = left_r.y + 24.0;

            fonts.text(
                "FPS, Gráficos e API Gráfica",
                lx,
                ly,
                14,
                Theme::TEXT_PRIMARY,
                true,
            );
            ly += 14.0;

            // FPS Preset Pills (2 clean rows)
            let fps_cur = match acc.custom_fps {
                Some(f) => format!("{} FPS", f),
                None => "Global".to_string(),
            };
            fonts.text(
                &format!("Limitador de FPS: {}", fps_cur),
                lx,
                ly + 14.0,
                13,
                Theme::CYAN,
                true,
            );
            ly += 22.0;

            let fps_presets: [(Option<u32>, &str); 10] = [
                (None, "Global"),
                (Some(5), "5"),
                (Some(10), "10"),
                (Some(15), "15"),
                (Some(24), "24"),
                (Some(30), "30"),
                (Some(60), "60"),
                (Some(120), "120"),
                (Some(144), "144"),
                (Some(240), "240"),
            ];
            let f_gap = 5.0;
            let f_w = (lw - f_gap * 4.0) / 5.0;
            for (i, (val, lbl)) in fps_presets.iter().enumerate() {
                let row = i / 5;
                let col = i % 5;
                let fr = Rect::new(
                    lx + (col as f32) * (f_w + f_gap),
                    ly + (row as f32) * 32.0,
                    f_w,
                    26.0,
                );
                let active = acc.custom_fps == *val;
                if button(
                    ui,
                    fonts,
                    fr,
                    lbl,
                    if active { Theme::CYAN } else { Theme::TEXT_SECONDARY },
                    active,
                ) {
                    acc.custom_fps = *val;
                    self.input_acc_fps = val.map(|v| v.to_string()).unwrap_or_default();
                    if !matches!(*val, Some(5) | Some(10) | Some(15) | Some(24)) {
                        acc.profile.eco_mode = false;
                    }
                    dirty = true;
                }
            }
            ly += 66.0;

            // Custom typed FPS input row (user can type any FPS value 5..999)
            let fps_lbl_w = 88.0;
            let fps_btn_w = 72.0;
            let fps_in_w = (lw - fps_lbl_w - fps_btn_w - 12.0).max(70.0);
            fonts.text(
                "Digitar FPS:",
                lx,
                ly + 19.0,
                12,
                Theme::TEXT_SECONDARY,
                true,
            );
            if text_input(
                ui,
                fonts,
                "acc_fps_input",
                Rect::new(lx + fps_lbl_w, ly, fps_in_w, 28.0),
                "Ex: 24, 45, 90...",
                &mut self.input_acc_fps,
                false,
                clip,
            ) {
                self.input_acc_fps.retain(|c| c.is_ascii_digit());
                if self.input_acc_fps.len() > 4 {
                    self.input_acc_fps.truncate(4);
                }
            }
            let enter_acc_fps = ui.active_input.as_deref() == Some("acc_fps_input")
                && is_key_pressed(KeyCode::Enter);
            let apply_acc_btn = Rect::new(lx + fps_lbl_w + fps_in_w + 6.0, ly, fps_btn_w, 28.0);
            if button(ui, fonts, apply_acc_btn, "Aplicar", Theme::CYAN, false) || enter_acc_fps {
                if self.input_acc_fps.trim().is_empty() {
                    acc.custom_fps = None;
                    dirty = true;
                    toast_msg = Some(format!("@{} voltou para FPS Global.", acc_name));
                } else if let Ok(v) = self.input_acc_fps.trim().parse::<u32>() {
                    let clamped = v.clamp(5, 999);
                    acc.custom_fps = Some(clamped);
                    self.input_acc_fps = clamped.to_string();
                    if clamped > 24 {
                        acc.profile.eco_mode = false;
                    }
                    dirty = true;
                    toast_msg = Some(format!("FPS de @{} definido para {} FPS.", acc_name, clamped));
                }
            }
            ly += 38.0;

            // Graphics Quality Slider (1 - 10) — displays real in-game level unless overridden
            let gfx_overridden = acc.profile.override_graphics || acc.profile.eco_mode;
            let shown_gq = if gfx_overridden {
                acc.profile.graphics_quality.clamp(1, 10)
            } else {
                live_gq
            };
            let mut gq_f = shown_gq as f32;
            let gq_lbl = if !gfx_overridden {
                format!("Nível {} (Jogo)", shown_gq)
            } else if shown_gq <= 1 {
                "1 (Mínimo)".to_string()
            } else if shown_gq >= 10 {
                "10 (Máximo)".to_string()
            } else {
                format!("Nível {}", shown_gq)
            };
            if slider_f32(
                ui,
                fonts,
                Rect::new(lx, ly, lw, 40.0),
                "Qualidade Gráfica",
                &gq_lbl,
                &mut gq_f,
                1.0,
                10.0,
                Theme::EMERALD,
            ) {
                let new_q = gq_f.round().clamp(1.0, 10.0) as u8;
                if new_q != shown_gq || !acc.profile.override_graphics {
                    acc.profile.graphics_quality = new_q;
                    acc.profile.override_graphics = true;
                    acc.profile.use_custom = true;
                    if new_q > 1 {
                        acc.profile.eco_mode = false;
                    }
                    dirty = true;
                }
            }
            ly += 46.0;

            // Mouse Sensitivity (Roblox-style 10 discrete blocks) — mirrors real in-game bars unless modified here
            let sens_overridden = acc.profile.override_sensitivity;
            let shown_sens = if sens_overridden {
                acc.profile.mouse_sensitivity
            } else {
                live_sens
            };
            let mut sens_bars = sensitivity_to_bars(shown_sens);
            let sens_lbl = if !sens_overridden {
                format!("{}/10 ({:.2}x • Jogo)", sens_bars, shown_sens)
            } else {
                format!("{}/10 ({:.2}x)", sens_bars, shown_sens)
            };
            if step_bars_control(
                ui,
                fonts,
                Rect::new(lx, ly, lw, 48.0),
                "Sensibilidade do Mouse",
                &sens_lbl,
                &mut sens_bars,
                1,
                true,
                if sens_overridden {
                    Theme::INDIGO
                } else {
                    Theme::mix(Theme::INDIGO, Theme::CYAN, 0.35)
                },
            ) {
                acc.profile.mouse_sensitivity = bars_to_sensitivity(sens_bars);
                acc.profile.override_sensitivity = true;
                dirty = true;
            }
            ly += 52.0;

            // Graphics API selector
            fonts.text(
                &format!("API Gráfica: {}", acc.profile.renderer.label()),
                lx,
                ly + 12.0,
                13,
                Theme::TEXT_SECONDARY,
                true,
            );
            ly += 19.0;
            let api_gap = 6.0;
            let api_w = (lw - api_gap * 3.0) / 4.0;
            for (i, mode) in RendererMode::all().iter().enumerate() {
                let ar = Rect::new(lx + (i as f32) * (api_w + api_gap), ly, api_w, 26.0);
                let active = acc.profile.renderer == *mode;
                if button(
                    ui,
                    fonts,
                    ar,
                    mode.short_label(),
                    if active { Theme::INDIGO } else { Theme::TEXT_SECONDARY },
                    active,
                ) {
                    acc.profile.renderer = *mode;
                    acc.profile.use_custom = true;
                    dirty = true;
                }
            }
            ly += 36.0;

            if toggle_switch(
                ui,
                fonts,
                lx,
                ly,
                lw,
                "Baixo Uso de CPU (EcoQoS)",
                Some("Prioridade baixa + Modo Eficiência"),
                &mut acc.profile.low_cpu_mode,
                Theme::EMERALD,
            ) {
                acc.profile.use_custom = true;
                if !acc.profile.low_cpu_mode {
                    acc.profile.eco_mode = false;
                }
                dirty = true;
            }
            ly += 44.0;

            if toggle_switch(
                ui,
                fonts,
                lx,
                ly,
                lw,
                "Baixo Uso de GPU (Ultra Leve)",
                Some("Voxel, sem AA, sem grama, sem DPI alto"),
                &mut acc.profile.low_gpu_mode,
                Theme::EMERALD,
            ) {
                acc.profile.use_custom = true;
                if acc.profile.low_gpu_mode {
                    acc.profile.disable_shadows = true;
                    acc.profile.low_textures = true;
                    acc.profile.disable_post_fx = true;
                } else {
                    acc.profile.eco_mode = false;
                }
                dirty = true;
            }
            ly += 44.0;

            if toggle_switch(
                ui,
                fonts,
                lx,
                ly,
                lw,
                "Monitor de Desempenho (HUD)",
                Some("Exibe FPS, GPU, CPU e RAM na janela desta conta"),
                &mut acc.profile.perf_overlay,
                Theme::CYAN,
            ) {
                if acc.profile.perf_overlay {
                    self.state.perf_settings.enabled = true;
                    if let Some(pid) = running_pid {
                        self.perf_overlay_disabled_pids.remove(&pid);
                    }
                }
                dirty = true;
            }

            // RIGHT CARD: Resolution Presets + Visual Reductions + Mute + Anti-AFK
            draw_card(right_r, Theme::BG_CARD, Theme::BORDER);
            let rx = right_r.x + 14.0;
            let rw = right_r.w - 28.0;
            let mut ry = right_r.y + 24.0;

            fonts.text(
                "Resolução, Otimizações & AFK",
                rx,
                ry,
                14,
                Theme::TEXT_PRIMARY,
                true,
            );
            ry += 14.0;

            let res_lbl = format!(
                "Resolução: {}",
                if acc.profile.resolution == ResolutionPreset::Default {
                    "Global (Padrão)"
                } else {
                    acc.profile.resolution.label()
                }
            );
            fonts.text(
                &truncate_for_width(fonts, &res_lbl, rw, 13),
                rx,
                ry + 14.0,
                13,
                Theme::EMERALD,
                true,
            );
            ry += 22.0;

            let r_gap = 6.0;
            let r_w = (rw - r_gap * 3.0) / 4.0;
            for (i, preset) in ResolutionPreset::all().iter().enumerate() {
                let row = i / 4;
                let col = i % 4;
                let rr = Rect::new(
                    rx + (col as f32) * (r_w + r_gap),
                    ry + (row as f32) * 32.0,
                    r_w,
                    26.0,
                );
                let active = acc.profile.resolution == *preset;
                if button(
                    ui,
                    fonts,
                    rr,
                    preset.short_label("Global"),
                    if active {
                        Theme::EMERALD
                    } else {
                        Theme::TEXT_SECONDARY
                    },
                    active,
                ) {
                    acc.profile.resolution = *preset;
                    acc.profile.compact_window =
                        matches!(preset, ResolutionPreset::Tiny360 | ResolutionPreset::Eco480);
                    dirty = true;
                }
            }
            ry += 70.0;

            if toggle_switch(
                ui,
                fonts,
                rx,
                ry,
                rw,
                "Dark Mode no Menu Iniciar",
                Some("Sempre inicia a tela do Roblox no tema escuro"),
                &mut acc.profile.dark_mode,
                Theme::INDIGO,
            ) {
                dark_toggled = true;
                dirty = true;
            }
            ry += 44.0;

            if toggle_switch(
                ui,
                fonts,
                rx,
                ry,
                rw,
                "Desativar Sombras",
                Some("FIntRenderShadowIntensity = 0"),
                &mut acc.profile.disable_shadows,
                Theme::CYAN,
            ) {
                acc.profile.use_custom = true;
                if !acc.profile.disable_shadows {
                    acc.profile.eco_mode = false;
                }
                dirty = true;
            }
            ry += 44.0;

            if toggle_switch(
                ui,
                fonts,
                rx,
                ry,
                rw,
                "Texturas no Mínimo",
                Some("Modo batata — menos VRAM e GPU"),
                &mut acc.profile.low_textures,
                Theme::CYAN,
            ) {
                acc.profile.use_custom = true;
                if !acc.profile.low_textures {
                    acc.profile.eco_mode = false;
                }
                dirty = true;
            }
            ry += 44.0;

            if toggle_switch(
                ui,
                fonts,
                rx,
                ry,
                rw,
                "Desativar Pós-Efeitos",
                Some("Remove bloom, blur e filtros pesados"),
                &mut acc.profile.disable_post_fx,
                Theme::CYAN,
            ) {
                acc.profile.use_custom = true;
                if !acc.profile.disable_post_fx {
                    acc.profile.eco_mode = false;
                }
                dirty = true;
            }
            ry += 44.0;

            // Roblox-style 10-bar Volume control — mirrors real in-game volume unless modified here
            let vol_overridden =
                acc.profile.override_volume || acc.profile.mute_audio || acc.profile.eco_mode;
            let shown_vol = if acc.profile.mute_audio || acc.profile.eco_mode {
                0.0
            } else if acc.profile.override_volume {
                acc.profile.master_volume.clamp(0.0, 1.0)
            } else {
                live_vol
            };
            let mut vol_bars = (shown_vol * 10.0).round() as u8;
            let vol_lbl = if !vol_overridden {
                if vol_bars == 0 {
                    "Mudo (0/10 • Jogo)".to_string()
                } else {
                    format!("{}/10 ({}% • Jogo)", vol_bars, vol_bars as u32 * 10)
                }
            } else if vol_bars == 0 {
                "Mudo (0/10)".to_string()
            } else {
                format!("{}/10 ({}%)", vol_bars, vol_bars as u32 * 10)
            };
            if volume_bars_control(
                ui,
                fonts,
                Rect::new(rx, ry, rw, 48.0),
                "Volume do Jogo",
                &vol_lbl,
                &mut vol_bars,
                true,
                if vol_overridden {
                    Theme::EMERALD
                } else {
                    Theme::mix(Theme::EMERALD, Theme::CYAN, 0.35)
                },
            ) {
                acc.profile.override_volume = true;
                acc.profile.master_volume = (vol_bars as f32) / 10.0;
                acc.profile.mute_audio = vol_bars == 0;
                if vol_bars > 0 {
                    acc.profile.eco_mode = false;
                }
                dirty = true;
            }
            ry += 54.0;

            if toggle_switch(
                ui,
                fonts,
                rx,
                ry,
                rw,
                "Anti-AFK Ativo nesta Conta",
                Some("Envia pulsos automáticos para não cair"),
                &mut acc.anti_afk,
                Theme::AMBER,
            ) {
                dirty = true;
            }
            ry += 44.0;

            // Per-account Auto-Join Game Place ID or Link
            fonts.text(
                "ID ou Link do Jogo (Início Instantâneo):",
                rx,
                ry + 11.0,
                12,
                Theme::CYAN,
                true,
            );
            ry += 17.0;
            let clr_w = 64.0;
            let pid_in_w = (rw - clr_w - 6.0).max(100.0);
            if text_input(
                ui,
                fonts,
                "acc_place_id_input",
                Rect::new(rx, ry, pid_in_w, 28.0),
                "Ex: 104067066727140 ou link (vazio = global)",
                &mut self.input_acc_place_id,
                false,
                clip,
            ) {
                acc.profile.auto_place_id = self.input_acc_place_id.trim().to_string();
                dirty = true;
            }
            if button(
                ui,
                fonts,
                Rect::new(rx + pid_in_w + 6.0, ry, clr_w, 28.0),
                "Limpar",
                Theme::TEXT_SECONDARY,
                false,
            ) {
                self.input_acc_place_id.clear();
                acc.profile.auto_place_id.clear();
                dirty = true;
            }
        }

        // Modal Footer
        let foot_y = mr.y + mr.h - 48.0;
        draw_line(
            mr.x + 16.0,
            foot_y - 8.0,
            mr.x + mr.w - 16.0,
            foot_y - 8.0,
            1.0,
            Theme::BORDER,
        );

        let reset_r = Rect::new(mr.x + 20.0, foot_y, 144.0, 34.0);
        if button(ui, fonts, reset_r, "Restaurar Global", Theme::TEXT_SECONDARY, false) {
            let acc = &mut self.state.accounts[acc_idx];
            acc.profile = AccountProfile::default();
            acc.custom_fps = None;
            self.input_acc_fps.clear();
            self.input_acc_place_id.clear();
            dirty = true;
            toast_msg = Some(format!("@{} restaurada para o padrão global.", acc_name));
        }

        let done_w = 144.0;
        let save_w = 104.0;
        let done_r = Rect::new(mr.x + mr.w - done_w - 20.0, foot_y, done_w, 34.0);
        let save_r = Rect::new(done_r.x - save_w - 8.0, foot_y, save_w, 34.0);

        let live_status = if is_running {
            "Clique em Salvar para gravar e aplicar imediatamente."
        } else {
            "Clique em Salvar para reescrever as configurações desta conta."
        };
        let status_avail = (save_r.x - (reset_r.x + reset_r.w + 20.0)).max(0.0);
        if status_avail >= 110.0 {
            fonts.text(
                &truncate_for_width(fonts, live_status, status_avail, 11),
                reset_r.x + reset_r.w + 10.0,
                foot_y + 21.0,
                11,
                Theme::TEXT_MUTED,
                false,
            );
        }

        let mut explicit_save = false;
        let mut close_after_save = false;
        if button(ui, fonts, save_r, "Salvar", Theme::CYAN, true) {
            explicit_save = true;
        }
        if button(ui, fonts, done_r, "Salvar e Fechar", Theme::EMERALD, true) {
            explicit_save = true;
            close_after_save = true;
        }

        if explicit_save {
            // Commit per-account Game ID / Link
            self.state.accounts[acc_idx].profile.auto_place_id =
                self.input_acc_place_id.trim().to_string();
            // Commit any typed custom FPS even if the user didn't click the small "Aplicar" button
            let typed = self.input_acc_fps.trim().to_string();
            if typed.is_empty() {
                if self.state.accounts[acc_idx].custom_fps.is_some()
                    && ui.active_input.as_deref() == Some("acc_fps_input")
                {
                    self.state.accounts[acc_idx].custom_fps = None;
                }
            } else if let Ok(v) = typed.parse::<u32>() {
                let clamped = v.clamp(5, 999);
                self.state.accounts[acc_idx].custom_fps = Some(clamped);
                self.input_acc_fps = clamped.to_string();
                if clamped > 24 {
                    self.state.accounts[acc_idx].profile.eco_mode = false;
                }
            }
            dirty = true;
            dark_toggled = true;
        }

        if dirty {
            // Persist Dark Mode to Roblox appStorage.json AND Roblox cloud theme API when toggled/saved
            if dark_toggled && !self.is_sandboxed() {
                let acc_uid = self.state.accounts[acc_idx].user_id;
                let acc_dark = self.state.accounts[acc_idx].profile.dark_mode;
                let acc_cookie = self.state.accounts[acc_idx].cookie_plain.clone();
                let all_uids: Vec<u64> = self
                    .state
                    .accounts
                    .iter()
                    .filter(|a| !a.is_demo && a.user_id > 0)
                    .map(|a| a.user_id)
                    .collect();
                let _ = roblox_config::apply_roblox_dark_mode(
                    if acc_uid > 0 { Some(acc_uid) } else { None },
                    acc_dark,
                    &all_uids,
                );
                if acc_cookie.len() >= 20 {
                    thread::spawn(move || {
                        let _ = roblox_api::set_user_theme(&acc_cookie, acc_dark);
                    });
                }
            }
            // On explicit Save, rewrite this account's explicitly overridden Roblox settings directly to disk
            // (when safe: no other different account running), keeping all untouched in-game settings intact!
            if explicit_save && !self.is_sandboxed() {
                let acc_clone = self.state.accounts[acc_idx].clone();
                let p = &acc_clone.profile;
                let ovr_g = p.override_graphics || p.eco_mode;
                let ovr_v = p.override_volume || p.mute_audio || p.eco_mode;
                let ovr_s = p.override_sensitivity;
                let ovr_f = acc_clone.custom_fps.is_some() || p.eco_mode;
                let ovr_ff = p.eco_mode
                    || p.low_gpu_mode
                    || p.disable_shadows
                    || p.low_textures
                    || p.disable_post_fx
                    || p.renderer != RendererMode::Auto;
                if (ovr_g || ovr_v || ovr_s || ovr_f || ovr_ff) && self.instances.len() <= 1 {
                    let (acc_rbx, acc_fps, ultra_eco, _) = roblox_config::resolve_account_settings(
                        &acc_clone,
                        &self.state.roblox_settings,
                        &self.state.fps_settings,
                    );
                    let _ = roblox_config::apply_account_launch_config_selective(
                        &self.installs,
                        &acc_rbx,
                        &acc_fps,
                        ultra_eco,
                        ovr_ff,
                        ovr_g,
                        ovr_v,
                        ovr_s,
                        ovr_f,
                    );
                    if let Some(live) = roblox_config::read_live_game_xml_settings() {
                        self.last_seen_xml_mtime = live.modified_epoch_secs;
                        self.live_game_xml = live;
                    }
                }
            }
            // If this account already has a running process, immediately apply CPU/EcoQoS, resolution & AFK changes!
            if let Some(pid) = running_pid {
                let acc = &self.state.accounts[acc_idx];
                let eco = acc.profile.eco_mode;
                let low_cpu = acc.profile.low_cpu_mode;
                let anti_afk = acc.anti_afk;
                let eff_res = acc
                    .profile
                    .effective_resolution(self.state.roblox_settings.resolution);
                if !self.is_sandboxed() {
                    let _ = win_engine::apply_process_eco_mode(pid, eco, low_cpu);
                    if let Some((rw, rh)) = eff_res.dimensions() {
                        if let Some(inst) = self.instances.iter().find(|i| i.pid == pid) {
                            if win_engine::set_window_resolution(inst.hwnd, rw, rh) {
                                self.resized_pids.insert(pid, (rw, rh));
                            }
                        }
                    }
                }
                if anti_afk {
                    self.afk_disabled_pids.remove(&pid);
                } else {
                    self.afk_disabled_pids.insert(pid);
                }
            }
            self.save_if_interactive();
            self.sync_perf_monitor(true);
            if explicit_save && toast_msg.is_none() {
                toast_msg = Some(format!(
                    "Configurações de @{} salvas e reescritas com sucesso!",
                    acc_name
                ));
            }
        }
        if close_after_save {
            self.config_modal_account_id = None;
            self.config_modal_scroll = 0.0;
        }
        if let Some(msg) = toast_msg {
            self.notify(&msg, false);
        }

        self.hud_items_drawn += 1;
    }

    fn draw_accounts_tab(
        &mut self,
        ui: &mut UiState,
        fonts: &UiFonts,
        area: Rect,
        clip: Option<&str>,
    ) {
        let compact = area.w < 700.0;

        // Section 1: Clean Account Header + Prominent "+ Adicionar Conta" Button
        let hdr_h = if compact { 104.0 } else { 74.0 };
        let hdr_r = Rect::new(area.x, area.y, area.w, hdr_h);
        draw_card(hdr_r, Theme::BG_CARD, Theme::BORDER);

        let hdr_max_w = if compact {
            hdr_r.w - 32.0
        } else {
            (hdr_r.w - 240.0).max(120.0)
        };
        fonts.text(
            &truncate_for_width(fonts, "Contas Roblox Conectadas", hdr_max_w, 18),
            hdr_r.x + 16.0,
            hdr_r.y + 28.0,
            18,
            Theme::TEXT_PRIMARY,
            true,
        );
        fonts.text(
            &truncate_for_width(
                fonts,
                "Clique em '+ Adicionar Conta' para fazer login real no site do Roblox e capturar ID e sessão automaticamente.",
                hdr_max_w,
                12,
            ),
            hdr_r.x + 16.0,
            hdr_r.y + 48.0,
            12,
            Theme::TEXT_SECONDARY,
            false,
        );

        let add_btn = if compact {
            Rect::new(hdr_r.x + 16.0, hdr_r.y + 58.0, hdr_r.w - 32.0, 34.0)
        } else {
            Rect::new(hdr_r.x + hdr_r.w - 214.0, hdr_r.y + 17.0, 196.0, 40.0)
        };
        if button(ui, fonts, add_btn, "+ Adicionar Conta", Theme::EMERALD, true) {
            self.login_modal_open = true;
            self.login_modal_tab = LoginModalTab::OfficialWeb;
            ui.active_input = None;
        }

        // Section 2: Quick Multi-Launch Bar
        let launch_y = hdr_r.y + hdr_h + 12.0;
        let is_home = self.state.launch_settings.launch_to_home;
        let launch_h = if compact {
            if is_home { 126.0 } else { 164.0 }
        } else {
            94.0
        };
        let launch_r = Rect::new(area.x, launch_y, area.w, launch_h);
        draw_card(launch_r, Theme::BG_CARD, Theme::BORDER);

        let selected_indices: Vec<usize> = self
            .state
            .accounts
            .iter()
            .enumerate()
            .filter(|(_, a)| a.selected)
            .map(|(i, _)| i)
            .collect();

        fonts.text(
            "Lançamento Multi-Contas",
            launch_r.x + 16.0,
            launch_r.y + 24.0,
            15,
            Theme::TEXT_PRIMARY,
            true,
        );
        let sel_txt = format!("{} selecionada(s)", selected_indices.len());
        let sel_m = fonts.measure(&sel_txt, 13, true);
        if compact {
            fonts.text(
                &sel_txt,
                launch_r.x + launch_r.w - sel_m.width - 16.0,
                launch_r.y + 24.0,
                13,
                Theme::EMERALD,
                true,
            );
        } else {
            fonts.text(
                &format!("{} conta(s) selecionada(s)", selected_indices.len()),
                launch_r.x + 212.0,
                launch_r.y + 24.0,
                13,
                Theme::EMERALD,
                true,
            );
        }

        // Mode toggle pills: Página Inicial vs Entrar em Jogo (ID)
        let (mode_home_r, mode_game_r) = if compact {
            let hw = (launch_r.w - 40.0) * 0.5;
            (
                Rect::new(launch_r.x + 16.0, launch_r.y + 36.0, hw, 28.0),
                Rect::new(launch_r.x + 24.0 + hw, launch_r.y + 36.0, hw, 28.0),
            )
        } else {
            let mg = Rect::new(launch_r.x + launch_r.w - 196.0, launch_r.y + 7.0, 180.0, 26.0);
            let mh = Rect::new(mg.x - 166.0, launch_r.y + 7.0, 158.0, 26.0);
            (mh, mg)
        };
        if button(
            ui,
            fonts,
            mode_home_r,
            "Página Inicial",
            if is_home { Theme::CYAN } else { Theme::TEXT_SECONDARY },
            is_home,
        ) {
            self.state.launch_settings.launch_to_home = true;
            self.save_if_interactive();
        }
        if button(
            ui,
            fonts,
            mode_game_r,
            "Entrar em Jogo (ID)",
            if !is_home { Theme::CYAN } else { Theme::TEXT_SECONDARY },
            !is_home,
        ) {
            self.state.launch_settings.launch_to_home = false;
            self.save_if_interactive();
        }

        if compact {
            let ly = launch_r.y + 74.0;
            if is_home {
                let play_lbl = format!("Abrir Selecionadas ({})", selected_indices.len());
                if button(
                    ui,
                    fonts,
                    Rect::new(launch_r.x + 16.0, ly, launch_r.w - 32.0, 38.0),
                    &play_lbl,
                    Theme::EMERALD,
                    true,
                ) {
                    self.launch_accounts(selected_indices);
                }
            } else {
                let half_w = (launch_r.w - 40.0) * 0.62;
                let job_w = (launch_r.w - 40.0) - half_w;
                text_input(
                    ui,
                    fonts,
                    "place_input",
                    Rect::new(launch_r.x + 16.0, ly, half_w, 34.0),
                    "Place ID ou link...",
                    &mut self.state.launch_settings.place_id_or_url,
                    false,
                    clip,
                );
                text_input(
                    ui,
                    fonts,
                    "job_input",
                    Rect::new(launch_r.x + 24.0 + half_w, ly, job_w, 34.0),
                    "Job ID",
                    &mut self.state.launch_settings.job_id,
                    false,
                    clip,
                );
                let play_lbl = format!("Entrar no Jogo ({})", selected_indices.len());
                if button(
                    ui,
                    fonts,
                    Rect::new(launch_r.x + 16.0, ly + 42.0, launch_r.w - 32.0, 36.0),
                    &play_lbl,
                    Theme::EMERALD,
                    true,
                ) {
                    self.launch_accounts(selected_indices);
                }
            }
        } else {
            let ly = launch_r.y + 42.0;
            if is_home {
                let info_w = (launch_r.w - 270.0).max(200.0);
                let info_r = Rect::new(launch_r.x + 16.0, ly, info_w, 38.0);
                draw_card(info_r, Theme::BG_INPUT, Theme::BORDER);
                fonts.text(
                    &truncate_for_width(
                        fonts,
                        "Abre o Roblox logado direto na Página Inicial para você escolher o jogo manualmente.",
                        info_r.w - 24.0,
                        13,
                    ),
                    info_r.x + 12.0,
                    info_r.y + 23.0,
                    13,
                    Theme::TEXT_SECONDARY,
                    false,
                );
                let play_all_x = info_r.x + info_r.w + 12.0;
                let play_all_w = (launch_r.x + launch_r.w - 16.0 - play_all_x).max(160.0);
                let play_lbl = format!("Abrir Selecionadas ({})", selected_indices.len());
                if button(
                    ui,
                    fonts,
                    Rect::new(play_all_x, ly, play_all_w, 38.0),
                    &play_lbl,
                    Theme::EMERALD,
                    true,
                ) {
                    self.launch_accounts(selected_indices);
                }
            } else {
                let place_w = (launch_r.w * 0.37).max(180.0);
                text_input(
                    ui,
                    fonts,
                    "place_input",
                    Rect::new(launch_r.x + 16.0, ly, place_w, 38.0),
                    "Place ID ou link do jogo / servidor VIP...",
                    &mut self.state.launch_settings.place_id_or_url,
                    false,
                    clip,
                );

                let job_x = launch_r.x + 24.0 + place_w;
                let job_w = (launch_r.w * 0.22).max(120.0);
                text_input(
                    ui,
                    fonts,
                    "job_input",
                    Rect::new(job_x, ly, job_w, 38.0),
                    "Job ID (opcional)",
                    &mut self.state.launch_settings.job_id,
                    false,
                    clip,
                );

                let play_all_x = job_x + job_w + 12.0;
                let play_all_w = (launch_r.x + launch_r.w - 16.0 - play_all_x).max(150.0);
                let play_lbl = format!("Entrar no Jogo ({})", selected_indices.len());
                if button(
                    ui,
                    fonts,
                    Rect::new(play_all_x, ly, play_all_w, 38.0),
                    &play_lbl,
                    Theme::EMERALD,
                    true,
                ) {
                    self.launch_accounts(selected_indices);
                }
            }
        }

        // Section 3: Account Management List
        let list_y = launch_r.y + launch_h + 12.0;
        let list_h = (area.y + area.h - list_y).max(180.0);
        let list_r = Rect::new(area.x, list_y, area.w, list_h);
        draw_card(list_r, Theme::BG_CARD, Theme::BORDER);

        let tb_y = list_r.y + 12.0;
        let rows_top = if compact {
            let sw = (list_r.w - 148.0).max(110.0);
            text_input(
                ui,
                fonts,
                "search_acc",
                Rect::new(list_r.x + 12.0, tb_y, sw, 30.0),
                "Buscar conta...",
                &mut self.search_query,
                false,
                clip,
            );
            let flt_r = Rect::new(list_r.x + 20.0 + sw, tb_y, (list_r.w - sw - 32.0).max(88.0), 30.0);
            let flt_lbl = format!(
                "{}",
                GROUP_FILTERS[self.group_filter_idx % GROUP_FILTERS.len()]
            );
            if button(ui, fonts, flt_r, &flt_lbl, Theme::CYAN, false) {
                self.group_filter_idx = (self.group_filter_idx + 1) % GROUP_FILTERS.len();
            }
            let r2y = tb_y + 36.0;
            let bw = (list_r.w - 48.0) / 4.0;
            if button(
                ui,
                fonts,
                Rect::new(list_r.x + 12.0, r2y, bw, 28.0),
                if self.avatar_refresh_in_flight { "..." } else { "Avatares" },
                Theme::CYAN,
                false,
            ) {
                self.refresh_all_avatars(true);
            }
            if button(ui, fonts, Rect::new(list_r.x + 20.0 + bw, r2y, bw, 28.0), "Sel. Todas", Theme::TEXT_SECONDARY, false) {
                for a in &mut self.state.accounts {
                    a.selected = true;
                }
            }
            if button(ui, fonts, Rect::new(list_r.x + 28.0 + bw * 2.0, r2y, bw, 28.0), "Limpar", Theme::TEXT_SECONDARY, false) {
                for a in &mut self.state.accounts {
                    a.selected = false;
                }
            }
            if button(ui, fonts, Rect::new(list_r.x + 36.0 + bw * 3.0, r2y, bw, 28.0), "Exportar", Theme::INDIGO, false) {
                if self.cli.demo_mode {
                    self.notify(
                        r"Backup exportado: C:\Users\Player\AppData\Roaming\RbxMultiManager\accounts_backup.json",
                        false,
                    );
                } else {
                    match storage::export_accounts_safe(&self.state) {
                        Ok(p) => self.notify(&format!("Backup exportado: {}", p), false),
                        Err(e) => self.notify(&e, true),
                    }
                }
            }
            draw_line(
                list_r.x + 12.0,
                r2y + 36.0,
                list_r.x + list_r.w - 12.0,
                r2y + 36.0,
                1.0,
                Theme::BORDER,
            );
            r2y + 44.0
        } else {
            text_input(
                ui,
                fonts,
                "search_acc",
                Rect::new(list_r.x + 14.0, tb_y, 210.0, 32.0),
                "Buscar conta, ID ou nota...",
                &mut self.search_query,
                false,
                clip,
            );

            let flt_r = Rect::new(list_r.x + 232.0, tb_y, 128.0, 32.0);
            let flt_lbl = format!(
                "Filtro: {}",
                GROUP_FILTERS[self.group_filter_idx % GROUP_FILTERS.len()]
            );
            if button(ui, fonts, flt_r, &flt_lbl, Theme::CYAN, false) {
                self.group_filter_idx = (self.group_filter_idx + 1) % GROUP_FILTERS.len();
            }

            let av_r = Rect::new(list_r.x + list_r.w - 436.0, tb_y, 94.0, 32.0);
            if button(
                ui,
                fonts,
                av_r,
                if self.avatar_refresh_in_flight {
                    "Atualiz..."
                } else {
                    "Avatares"
                },
                Theme::CYAN,
                false,
            ) {
                self.refresh_all_avatars(true);
            }
            let sel_all_r = Rect::new(list_r.x + list_r.w - 334.0, tb_y, 102.0, 32.0);
            if button(ui, fonts, sel_all_r, "Sel. Todas", Theme::TEXT_SECONDARY, false) {
                for a in &mut self.state.accounts {
                    a.selected = true;
                }
            }
            let clr_sel_r = Rect::new(list_r.x + list_r.w - 224.0, tb_y, 94.0, 32.0);
            if button(ui, fonts, clr_sel_r, "Limpar", Theme::TEXT_SECONDARY, false) {
                for a in &mut self.state.accounts {
                    a.selected = false;
                }
            }
            let exp_r = Rect::new(list_r.x + list_r.w - 122.0, tb_y, 108.0, 32.0);
            if button(ui, fonts, exp_r, "Exportar", Theme::INDIGO, false) {
                if self.cli.demo_mode {
                    self.notify(
                        r"Backup exportado: C:\Users\Player\AppData\Roaming\RbxMultiManager\accounts_backup.json",
                        false,
                    );
                } else {
                    match storage::export_accounts_safe(&self.state) {
                        Ok(p) => self.notify(&format!("Backup exportado: {}", p), false),
                        Err(e) => self.notify(&e, true),
                    }
                }
            }

            draw_line(
                list_r.x + 12.0,
                tb_y + 42.0,
                list_r.x + list_r.w - 12.0,
                tb_y + 42.0,
                1.0,
                Theme::BORDER,
            );
            tb_y + 52.0
        };

        let filter_group = GROUP_FILTERS[self.group_filter_idx % GROUP_FILTERS.len()];
        let q = self.search_query.trim().to_ascii_lowercase();
        let matching: Vec<usize> = self
            .state
            .accounts
            .iter()
            .enumerate()
            .filter(|(_, a)| {
                let grp_ok = filter_group == "Todas" || a.group.eq_ignore_ascii_case(filter_group);
                let q_ok = q.is_empty()
                    || a.username.to_ascii_lowercase().contains(&q)
                    || a.display_name.to_ascii_lowercase().contains(&q)
                    || a.note.to_ascii_lowercase().contains(&q)
                    || a.user_id.to_string().contains(&q);
                grp_ok && q_ok
            })
            .map(|(i, _)| i)
            .collect();

        let rows_h = (list_r.y + list_r.h - rows_top - 10.0).max(40.0);
        let row_h = if compact { 98.0 } else { 64.0 };
        let row_gap = 8.0;
        let viewport_r = Rect::new(list_r.x + 2.0, rows_top - 2.0, list_r.w - 4.0, rows_h + 4.0);
        let total_rows_h = if matching.is_empty() {
            0.0
        } else {
            (matching.len() as f32) * (row_h + row_gap) - row_gap
        };
        let max_scroll = (total_rows_h - rows_h).max(0.0);

        if ui.hovered(viewport_r) && ui.scroll_delta.abs() > 0.001 {
            self.accounts_scroll =
                (self.accounts_scroll - ui.scroll_delta * 52.0).clamp(0.0, max_scroll);
        } else {
            self.accounts_scroll = self.accounts_scroll.min(max_scroll);
        }

        if matching.is_empty() {
            self.accounts_scrollbar_dragging = false;
            fonts.text(
                &truncate_for_width(
                    fonts,
                    "Nenhuma conta encontrada. Clique em '+ Adicionar Conta' acima para fazer login.",
                    list_r.w - 36.0,
                    14,
                ),
                list_r.x + 18.0,
                rows_top + 32.0,
                14,
                Theme::TEXT_MUTED,
                false,
            );
            return;
        }

        // Visible + draggable vertical scrollbar inside the Accounts card whenever accounts exceed viewport
        let has_sb = max_scroll > 1.0;
        let sb_pad = if has_sb { 14.0 } else { 0.0 };
        if has_sb {
            let track_r = Rect::new(list_r.x + list_r.w - 13.0, rows_top, 7.0, rows_h);
            let visible_ratio = (rows_h / total_rows_h.max(1.0)).clamp(0.10, 1.0);
            let thumb_h = (track_r.h * visible_ratio).max(28.0).min(track_r.h);
            let hit_r = Rect::new(track_r.x - 5.0, track_r.y, track_r.w + 10.0, track_r.h);
            if !ui.mouse_down {
                self.accounts_scrollbar_dragging = false;
            } else if ui.clicked && ui.hovered(hit_r) {
                self.accounts_scrollbar_dragging = true;
            }
            if self.accounts_scrollbar_dragging {
                let denom = (track_r.h - thumb_h).max(1.0);
                let frac = ((ui.mouse.y - track_r.y - thumb_h * 0.5) / denom).clamp(0.0, 1.0);
                self.accounts_scroll = frac * max_scroll;
            }
            let scroll_frac = (self.accounts_scroll / max_scroll).clamp(0.0, 1.0);
            let thumb_y = track_r.y + scroll_frac * (track_r.h - thumb_h);
            let sb_hov = self.accounts_scrollbar_dragging || ui.hovered(hit_r);
            draw_rounded_rect(track_r, 3.5, Color::new(0.10, 0.14, 0.22, 0.70));
            let thumb_col = if self.accounts_scrollbar_dragging {
                Theme::CYAN
            } else if sb_hov {
                Theme::mix(Theme::TEXT_MUTED, Theme::CYAN, 0.55)
            } else {
                Color::new(0.32, 0.42, 0.58, 0.80)
            };
            draw_rounded_rect(Rect::new(track_r.x, thumb_y, track_r.w, thumb_h), 3.5, thumb_col);
        } else {
            self.accounts_scrollbar_dragging = false;
        }

        let mut action_launch: Option<usize> = None;
        let mut action_relogin: Option<String> = None;
        let mut action_profile_picker: Option<String> = None;
        let mut action_validate: Option<usize> = None;
        let mut action_config: Option<String> = None;
        let mut action_delete: Option<usize> = None;
        let mut action_swap: Option<(usize, usize)> = None;
        let mut action_eco_pid: Option<(String, bool)> = None;
        let mut state_dirty = false;

        let clip_r = Rect::new(
            list_r.x + 2.0,
            rows_top - 1.0,
            (list_r.w - 4.0 - sb_pad).max(1.0),
            (rows_h + 2.0).max(1.0),
        );
        let mut rows_ui = ui.clipped_to(clip_r);
        begin_clip(clip_r, ui.scale);

        let total_matching = matching.len();
        for (vis_idx, acc_idx) in matching.iter().enumerate() {
            let y = rows_top + (vis_idx as f32) * (row_h + row_gap) - self.accounts_scroll;
            if y + row_h < rows_top - 2.0 || y > rows_top + rows_h + 2.0 {
                continue;
            }
            let row_r = Rect::new(list_r.x + 12.0, y, (list_r.w - 24.0 - sb_pad).max(160.0), row_h);
            let acc = &mut self.state.accounts[*acc_idx];
            let ui = &mut rows_ui;

            let border = if acc.selected {
                Theme::mix(Theme::BORDER, Theme::CYAN, 0.50)
            } else {
                Theme::BORDER
            };
            draw_card(row_r, Theme::BG_CARD_ALT, border);

            // Reorder Up / Down buttons
            let up_r = Rect::new(row_r.x + 8.0, row_r.y + 9.0, 22.0, 20.0);
            let dn_r = Rect::new(row_r.x + 8.0, row_r.y + 33.0, 22.0, 20.0);
            if arrow_button(ui, up_r, true, vis_idx > 0) {
                action_swap = Some((*acc_idx, matching[vis_idx - 1]));
            }
            if arrow_button(ui, dn_r, false, vis_idx + 1 < total_matching) {
                action_swap = Some((*acc_idx, matching[vis_idx + 1]));
            }

            // Selection Checkbox
            let cb_r = Rect::new(row_r.x + 36.0, row_r.y + 20.0, 22.0, 22.0);
            draw_rounded_rect(
                cb_r,
                5.0,
                if acc.selected {
                    Theme::CYAN
                } else {
                    Theme::BG_INPUT
                },
            );
            if acc.selected {
                draw_line(
                    cb_r.x + 5.0,
                    cb_r.y + 11.5,
                    cb_r.x + 9.5,
                    cb_r.y + 16.0,
                    2.4,
                    Theme::BG_APP,
                );
                draw_line(
                    cb_r.x + 9.5,
                    cb_r.y + 16.0,
                    cb_r.x + 17.0,
                    cb_r.y + 6.5,
                    2.4,
                    Theme::BG_APP,
                );
            }
            if ui.hovered(cb_r) && ui.clicked {
                acc.selected = !acc.selected;
                state_dirty = true;
            }

            // Roblox Profile Avatar
            let av_x = row_r.x + 84.0;
            let av_y = row_r.y + 31.0;
            let av_rad = 19.0;
            if let Some(tex) = self.avatars.get(&acc.user_id) {
                draw_circle(av_x, av_y, av_rad + 1.5, Theme::BORDER_HOVER);
                draw_circle(av_x, av_y, av_rad, Theme::BG_INPUT);
                draw_texture_ex(
                    tex,
                    av_x - av_rad,
                    av_y - av_rad,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(av_rad * 2.0, av_rad * 2.0)),
                        ..Default::default()
                    },
                );
            } else {
                draw_circle(av_x, av_y, av_rad, avatar_color_for(&acc.username));
                let initial = acc
                    .username
                    .chars()
                    .next()
                    .unwrap_or('R')
                    .to_ascii_uppercase()
                    .to_string();
                let im = fonts.measure(&initial, 16, true);
                fonts.text(
                    &initial,
                    av_x - im.width * 0.5,
                    av_y + im.height * 0.36,
                    16,
                    Theme::BG_APP,
                    true,
                );
            }

            let (btn_play, btn_eco, btn_prof, btn_cfg, btn_val, btn_del, max_info_w) = if compact {
                let by = row_r.y + 60.0;
                let gap = 5.0;
                let bw = (row_r.w - 20.0 - gap * 5.0) / 6.0;
                let bx0 = row_r.x + 10.0;
                (
                    Rect::new(bx0, by, bw, 28.0),
                    Rect::new(bx0 + (bw + gap), by, bw, 28.0),
                    Rect::new(bx0 + (bw + gap) * 2.0, by, bw, 28.0),
                    Rect::new(bx0 + (bw + gap) * 3.0, by, bw, 28.0),
                    Rect::new(bx0 + (bw + gap) * 4.0, by, bw, 28.0),
                    Rect::new(bx0 + (bw + gap) * 5.0, by, bw, 28.0),
                    (row_r.w - 124.0).max(120.0),
                )
            } else {
                let right_edge = row_r.x + row_r.w - 12.0;
                let b_del = Rect::new(right_edge - 68.0, row_r.y + 16.0, 68.0, 32.0);
                let b_val = Rect::new(b_del.x - 66.0, row_r.y + 16.0, 60.0, 32.0);
                let b_cfg = Rect::new(b_val.x - 64.0, row_r.y + 16.0, 58.0, 32.0);
                let b_prof = Rect::new(b_cfg.x - 66.0, row_r.y + 16.0, 60.0, 32.0);
                let b_eco = Rect::new(b_prof.x - 64.0, row_r.y + 16.0, 58.0, 32.0);
                let b_play = Rect::new(b_eco.x - 68.0, row_r.y + 16.0, 62.0, 32.0);
                (
                    b_play,
                    b_eco,
                    b_prof,
                    b_cfg,
                    b_val,
                    b_del,
                    (b_play.x - (row_r.x + 114.0) - 12.0).max(120.0),
                )
            };

            let info_x = row_r.x + 114.0;
            let has_profile_pill = acc.profile.eco_mode
                || acc.profile.use_custom
                || acc.custom_fps.is_some()
                || acc.profile.resolution != ResolutionPreset::Default;
            let pill_reserve = if has_profile_pill { 164.0 } else { 86.0 };
            let shown_name = truncate_for_width(
                fonts,
                &acc.display_name,
                (max_info_w - pill_reserve).max(80.0),
                15,
            );
            let name_w = fonts.measure(&shown_name, 15, true).width;
            fonts.text(
                &shown_name,
                info_x,
                row_r.y + 24.0,
                15,
                Theme::TEXT_PRIMARY,
                true,
            );

            let (st_bg, st_fg) = match acc.status {
                AccountStatus::Valid => (
                    Theme::mix(Theme::BG_CARD_ALT, Theme::EMERALD, 0.22),
                    Theme::EMERALD,
                ),
                AccountStatus::Running => (
                    Theme::mix(Theme::BG_CARD_ALT, Theme::CYAN, 0.24),
                    Theme::CYAN,
                ),
                AccountStatus::Expired => (
                    Theme::mix(Theme::BG_CARD_ALT, Theme::ROSE, 0.22),
                    Theme::ROSE,
                ),
                AccountStatus::Checking => (
                    Theme::mix(Theme::BG_CARD_ALT, Theme::AMBER, 0.22),
                    Theme::AMBER,
                ),
                AccountStatus::Demo => (
                    Theme::mix(Theme::BG_CARD_ALT, Theme::INDIGO, 0.25),
                    Color::new(0.72, 0.76, 1.0, 1.0),
                ),
                AccountStatus::Offline => (Theme::BG_INPUT, Theme::TEXT_MUTED),
            };
            let st_w = draw_pill(
                fonts,
                info_x + name_w + 8.0,
                row_r.y + 8.0,
                acc.status.label(),
                st_bg,
                st_fg,
                11,
            );

            if has_profile_pill {
                let (p_txt, p_col): (String, Color) = if acc.profile.eco_mode {
                    ("ECO AFK".to_string(), Theme::EMERALD)
                } else if let Some(ref pname) = acc.profile.applied_profile_name {
                    (format!("Perfil: {}", pname), Theme::INDIGO)
                } else {
                    ("Custom".to_string(), Theme::CYAN)
                };
                let pill_x = info_x + name_w + 8.0 + st_w + 6.0;
                let avail_pill_w = (info_x + max_info_w - pill_x).max(0.0);
                if avail_pill_w >= 54.0 {
                    let shown_p = truncate_for_width(fonts, &p_txt, (avail_pill_w - 18.0).max(36.0), 11);
                    draw_pill(
                        fonts,
                        pill_x,
                        row_r.y + 8.0,
                        &shown_p,
                        Theme::mix(Theme::BG_CARD_ALT, p_col, 0.22),
                        p_col,
                        11,
                    );
                }
            }

            let id_part = if acc.user_id > 0 {
                format!("ID {}", acc.user_id)
            } else {
                "Sem ID".to_string()
            };
            let prof_tag = acc.profile.summary_tag(acc.custom_fps);
            let sub = if let Some(pt) = prof_tag {
                let afk_s = if acc.anti_afk { "AFK ON" } else { "AFK OFF" };
                format!("@{}  •  {}  •  {}", acc.username, pt, afk_s)
            } else if acc.note.is_empty() {
                format!("@{}  •  {}  •  Grupo: {}", acc.username, id_part, acc.group)
            } else {
                format!("@{}  •  {}  •  {}", acc.username, id_part, acc.note)
            };
            fonts.text(
                &truncate_for_width(fonts, &sub, max_info_w, 12),
                info_x,
                row_r.y + 44.0,
                12,
                Theme::TEXT_SECONDARY,
                false,
            );

            let is_expired = acc.status == AccountStatus::Expired;
            let row_btn_lbl = if is_expired {
                "Relogar"
            } else if self.state.launch_settings.launch_to_home {
                "Abrir"
            } else {
                "Jogar"
            };
            if button(
                ui,
                fonts,
                btn_play,
                row_btn_lbl,
                if is_expired { Theme::AMBER } else { Theme::EMERALD },
                true,
            ) {
                if is_expired {
                    action_relogin = Some(acc.id.clone());
                } else {
                    action_launch = Some(*acc_idx);
                }
            }
            let eco_on = acc.profile.eco_mode;
            let eco_lbl = if eco_on { "Eco ON" } else { "Eco" };
            if button(
                ui,
                fonts,
                btn_eco,
                eco_lbl,
                if eco_on { Theme::AMBER } else { Theme::TEXT_SECONDARY },
                eco_on,
            ) {
                if eco_on {
                    let keep_place = acc.profile.auto_place_id.clone();
                    acc.profile = AccountProfile::default();
                    acc.profile.auto_place_id = keep_place;
                    acc.custom_fps = None;
                    action_eco_pid = Some((acc.id.clone(), false));
                } else {
                    let keep_place = acc.profile.auto_place_id.clone();
                    acc.profile = AccountProfile::eco_afk();
                    acc.profile.auto_place_id = keep_place;
                    acc.custom_fps = Some(24);
                    acc.anti_afk = true;
                    action_eco_pid = Some((acc.id.clone(), true));
                }
                state_dirty = true;
            }
            let has_named_prof = acc.profile.applied_profile_name.is_some();
            if button(
                ui,
                fonts,
                btn_prof,
                "Perfil",
                if has_named_prof { Theme::INDIGO } else { Theme::CYAN },
                has_named_prof,
            ) {
                action_profile_picker = Some(acc.id.clone());
            }
            let cfg_active = acc.profile.use_custom
                || acc.custom_fps.is_some()
                || acc.profile.resolution != ResolutionPreset::Default
                || !acc.profile.auto_place_id.trim().is_empty();
            if button(
                ui,
                fonts,
                btn_cfg,
                "Config",
                if cfg_active { Theme::CYAN } else { Theme::INDIGO },
                false,
            ) {
                action_config = Some(acc.id.clone());
            }
            if button(ui, fonts, btn_val, "Validar", Theme::CYAN, false) {
                action_validate = Some(*acc_idx);
            }
            if button(ui, fonts, btn_del, "Remover", Theme::ROSE, false) {
                action_delete = Some(*acc_idx);
            }
        }
        end_clip();

        if let Some((a, b)) = action_swap {
            if a < self.state.accounts.len() && b < self.state.accounts.len() {
                self.state.accounts.swap(a, b);
                state_dirty = true;
            }
        }
        if let Some((acc_id, turned_on)) = action_eco_pid {
            if turned_on {
                self.apply_volume_zero_on_disk();
            }
            if let Some(&pid) = self.running_pids.get(&acc_id) {
                if !self.is_sandboxed() {
                    let _ = win_engine::apply_process_eco_mode(pid, turned_on, turned_on);
                    if turned_on {
                        if let Some(inst) = self.instances.iter().find(|i| i.pid == pid) {
                            if win_engine::set_window_resolution(inst.hwnd, 480, 320) {
                                self.resized_pids.insert(pid, (480, 320));
                            }
                        }
                    }
                }
            }
            if let Some(acc) = self.state.accounts.iter().find(|a| a.id == acc_id) {
                let msg = if turned_on {
                    format!(
                        "Modo Económico AFK ativado em @{} (24 FPS, Vulkan, volume 0, gráficos 1).",
                        acc.username
                    )
                } else {
                    format!("@{} voltou ao perfil global.", acc.username)
                };
                self.notify(&msg, false);
            }
        }
        if let Some(pick_id) = action_profile_picker {
            self.profile_picker_account_id = Some(pick_id);
            self.profile_picker_scroll = 0.0;
            ui.active_input = None;
        }
        if let Some(cfg_id) = action_config {
            self.sync_from_live_roblox_xml(true);
            self.input_acc_fps = self
                .state
                .accounts
                .iter()
                .find(|a| a.id == cfg_id)
                .and_then(|a| a.custom_fps)
                .map(|v| v.to_string())
                .unwrap_or_default();
            self.input_acc_place_id = self
                .state
                .accounts
                .iter()
                .find(|a| a.id == cfg_id)
                .map(|a| a.profile.auto_place_id.clone())
                .unwrap_or_default();
            self.config_modal_account_id = Some(cfg_id);
            self.config_modal_scroll = 0.0;
            ui.active_input = None;
        }
        if let Some(relog_id) = action_relogin {
            self.start_relogin_for_account(relog_id, true);
        }
        if let Some(i) = action_launch {
            self.launch_accounts(vec![i]);
        }
        if let Some(i) = action_validate {
            if self.cli.demo_mode {
                if let Some(acc) = self.state.accounts.get_mut(i) {
                    if !self.running_pids.contains_key(&acc.id) {
                        acc.status = AccountStatus::Valid;
                    }
                    acc.last_checked = "Agora".to_string();
                    let uname = acc.username.clone();
                    self.notify(&format!("Simulação: @{} validada (Sessão Válida).", uname), false);
                }
            } else if let Some(acc) = self.state.accounts.get_mut(i) {
                if acc.cookie_plain.len() < 20 {
                    self.notify(
                        "Esta conta ainda não tem sessão real. Use '+ Adicionar Conta' para entrar.",
                        true,
                    );
                } else {
                    acc.status = AccountStatus::Checking;
                    let id = acc.id.clone();
                    let cookie = acc.cookie_plain.clone();
                    self.spawn_validate_account(id, cookie);
                    self.notify("Revalidando sessão com o Roblox...", false);
                }
            }
        }
        if let Some(i) = action_delete {
            let name = self.state.accounts[i].username.clone();
            self.state.accounts.remove(i);
            state_dirty = true;
            self.notify(&format!("Conta '{}' removida.", name), false);
        }
        if state_dirty {
            self.save_if_interactive();
        }
    }

    fn draw_multi_instance_tab(&mut self, ui: &mut UiState, fonts: &UiFonts, area: Rect) -> f32 {
        let compact = area.w < 740.0;
        let hero_h = if compact { 286.0 } else { 202.0 };
        let hero_r = Rect::new(area.x, area.y, area.w, hero_h);
        draw_card(
            hero_r,
            Theme::BG_CARD,
            if self.mutex_lock.is_active() {
                Theme::mix(Theme::BORDER, Theme::EMERALD, 0.55)
            } else {
                Theme::BORDER
            },
        );

        let hero_txt_w = if compact {
            hero_r.w - 36.0
        } else {
            (hero_r.w - 266.0).max(160.0)
        };
        fonts.text(
            &truncate_for_width(fonts, "Motor de Múltiplas Instâncias do Roblox", hero_txt_w, 18),
            hero_r.x + 18.0,
            hero_r.y + 28.0,
            18,
            Theme::TEXT_PRIMARY,
            true,
        );
        fonts.text(
            &truncate_for_width(
                fonts,
                "Mantém os handles de singleton no Windows para permitir várias contas abertas.",
                hero_txt_w,
                13,
            ),
            hero_r.x + 18.0,
            hero_r.y + 50.0,
            13,
            Theme::TEXT_SECONDARY,
            false,
        );
        if !compact {
            fonts.text(
                &truncate_for_width(
                    fonts,
                    "Ative antes de iniciar a primeira instância do Roblox para evitar conflitos.",
                    hero_txt_w,
                    13,
                ),
                hero_r.x + 18.0,
                hero_r.y + 68.0,
                13,
                Theme::TEXT_SECONDARY,
                false,
            );
        }

        let status_txt = format!("Status: {}", self.mutex_lock.status_note());
        let status_w = if compact {
            hero_r.w - 36.0
        } else {
            (hero_r.w - 340.0).max(160.0)
        };
        fonts.text(
            &truncate_for_width(fonts, &status_txt, status_w, 14),
            hero_r.x + 18.0,
            if compact { hero_r.y + 76.0 } else { hero_r.y + 104.0 },
            14,
            if self.mutex_lock.is_active() {
                Theme::EMERALD
            } else {
                Theme::AMBER
            },
            true,
        );

        let toggle_btn = if compact {
            Rect::new(hero_r.x + 18.0, hero_r.y + 92.0, hero_r.w - 36.0, 38.0)
        } else {
            Rect::new(hero_r.x + hero_r.w - 236.0, hero_r.y + 24.0, 216.0, 44.0)
        };
        let btn_lbl = if self.mutex_lock.is_active() {
            "Desativar Multi-Instância"
        } else {
            "Ativar Multi-Instância"
        };
        if button(
            ui,
            fonts,
            toggle_btn,
            btn_lbl,
            if self.mutex_lock.is_active() {
                Theme::ROSE
            } else {
                Theme::EMERALD
            },
            true,
        ) {
            if self.mutex_lock.is_active() {
                self.mutex_lock.disable();
                self.state.launch_settings.auto_enable_mutex = false;
                self.save_if_interactive();
                self.notify("Multi-Instância desativada.", false);
            } else {
                let res = if self.cli.demo_mode {
                    self.mutex_lock.enable_simulated()
                } else {
                    self.mutex_lock.enable()
                };
                match res {
                    Ok(m) => {
                        self.state.launch_settings.auto_enable_mutex = true;
                        self.save_if_interactive();
                        self.notify(&m, false);
                    }
                    Err(e) => self.notify(&e, true),
                }
            }
        }

        let mut delay = self.state.launch_settings.stagger_delay_sec;
        let slider_r = if compact {
            Rect::new(hero_r.x + 18.0, hero_r.y + 142.0, hero_r.w - 36.0, 42.0)
        } else {
            Rect::new(hero_r.x + hero_r.w - 310.0, hero_r.y + 82.0, 290.0, 42.0)
        };
        if slider_f32(
            ui,
            fonts,
            slider_r,
            "Intervalo entre contas ao abrir",
            &format!("{:.1} s", delay),
            &mut delay,
            1.0,
            15.0,
            Theme::CYAN,
        ) {
            self.state.launch_settings.stagger_delay_sec = (delay * 2.0).round() / 2.0;
            self.save_if_interactive();
        }

        // Extra Multi-Instance options strip inside Hero Card
        let opt_sep_y = if compact { hero_r.y + 194.0 } else { hero_r.y + 138.0 };
        draw_line(
            hero_r.x + 16.0,
            opt_sep_y,
            hero_r.x + hero_r.w - 16.0,
            opt_sep_y,
            1.0,
            Theme::BORDER,
        );
        let mut opt_dirty = false;
        if compact {
            if toggle_switch(
                ui,
                fonts,
                hero_r.x + 18.0,
                opt_sep_y + 10.0,
                hero_r.w - 36.0,
                "Ativar automaticamente ao abrir",
                None,
                &mut self.state.launch_settings.auto_enable_mutex,
                Theme::EMERALD,
            ) {
                opt_dirty = true;
            }
            if toggle_switch(
                ui,
                fonts,
                hero_r.x + 18.0,
                opt_sep_y + 46.0,
                hero_r.w - 36.0,
                "CPU baixa em segundo plano",
                None,
                &mut self.state.fps_settings.low_cpu_background,
                Theme::AMBER,
            ) {
                opt_dirty = true;
            }
        } else {
            let half_w = (hero_r.w - 56.0) * 0.5;
            if toggle_switch(
                ui,
                fonts,
                hero_r.x + 18.0,
                opt_sep_y + 12.0,
                half_w,
                "Ativar automaticamente ao abrir",
                Some("Habilita o mutex assim que o programa inicia"),
                &mut self.state.launch_settings.auto_enable_mutex,
                Theme::EMERALD,
            ) {
                opt_dirty = true;
            }
            if toggle_switch(
                ui,
                fonts,
                hero_r.x + 38.0 + half_w,
                opt_sep_y + 12.0,
                half_w,
                "CPU baixa em segundo plano",
                Some("Reduz prioridade das janelas secundárias do Roblox"),
                &mut self.state.fps_settings.low_cpu_background,
                Theme::AMBER,
            ) {
                opt_dirty = true;
            }
        }
        if opt_dirty {
            self.save_if_interactive();
        }

        let det_y = hero_r.y + hero_h + 12.0;
        let det_h = if compact { 112.0 } else { 86.0 };
        let det_r = Rect::new(area.x, det_y, area.w, det_h);
        let is_roblox_outdated = match (self.installs.first(), self.latest_roblox_version.as_deref())
        {
            (Some(inst), Some(lv)) => !inst.version_name.eq_ignore_ascii_case(lv),
            _ => false,
        };
        draw_card(
            det_r,
            Theme::BG_CARD,
            if is_roblox_outdated {
                Theme::AMBER
            } else {
                Theme::BORDER
            },
        );
        fonts.text(
            "Cliente Roblox Detectado",
            det_r.x + 18.0,
            det_r.y + 24.0,
            15,
            Theme::TEXT_PRIMARY,
            true,
        );
        if is_roblox_outdated {
            let hdr_w = fonts.measure("Cliente Roblox Detectado", 15, true).width;
            draw_pill(
                fonts,
                det_r.x + 26.0 + hdr_w,
                det_r.y + 9.0,
                "Desatualizado",
                Theme::mix(Theme::BG_CARD_ALT, Theme::AMBER, 0.28),
                Theme::AMBER,
                11,
            );
        } else if self.latest_roblox_version.is_some() && !self.installs.is_empty() {
            let hdr_w = fonts.measure("Cliente Roblox Detectado", 15, true).width;
            draw_pill(
                fonts,
                det_r.x + 26.0 + hdr_w,
                det_r.y + 9.0,
                "Atualizado",
                Theme::mix(Theme::BG_CARD_ALT, Theme::EMERALD, 0.22),
                Theme::EMERALD,
                11,
            );
        }
        let det_txt_w = if compact {
            det_r.w - 36.0
        } else {
            (det_r.w - 332.0).max(160.0)
        };
        if let Some(inst) = self.installs.first() {
            let line = format!("Versão: {} — {}", inst.version_name, inst.exe_path);
            fonts.text(
                &truncate_for_width(fonts, &line, det_txt_w, 13),
                det_r.x + 18.0,
                det_r.y + 48.0,
                13,
                if is_roblox_outdated {
                    Theme::AMBER
                } else {
                    Theme::CYAN
                },
                false,
            );
        } else {
            fonts.text(
                &truncate_for_width(
                    fonts,
                    "RobloxPlayerBeta.exe não encontrado automaticamente (usará protocolo).",
                    det_txt_w,
                    13,
                ),
                det_r.x + 18.0,
                det_r.y + 48.0,
                13,
                Theme::AMBER,
                false,
            );
        }
        let (upd_rbx_r, rescan_r) = if compact {
            let hw = (det_r.w - 44.0) * 0.5;
            (
                Rect::new(det_r.x + 18.0, det_r.y + 66.0, hw, 32.0),
                Rect::new(det_r.x + 26.0 + hw, det_r.y + 66.0, hw, 32.0),
            )
        } else {
            (
                Rect::new(det_r.x + det_r.w - 304.0, det_r.y + 25.0, 146.0, 34.0),
                Rect::new(det_r.x + det_r.w - 150.0, det_r.y + 25.0, 132.0, 34.0),
            )
        };
        let upd_lbl = if self.roblox_client_updating {
            "Atualizando..."
        } else {
            "Atualizar Roblox"
        };
        if button(
            ui,
            fonts,
            upd_rbx_r,
            upd_lbl,
            if is_roblox_outdated {
                Theme::AMBER
            } else {
                Theme::EMERALD
            },
            is_roblox_outdated && !self.roblox_client_updating,
        ) && !self.roblox_client_updating
        {
            if self.cli.demo_mode {
                self.notify("Modo demonstração: cliente Roblox já está atualizado.", false);
            } else {
                self.roblox_client_updating = true;
                self.notify("Verificando e atualizando cliente Roblox...", false);
                let tx_u = self.worker_tx.clone();
                thread::spawn(move || {
                    let latest = roblox_api::fetch_latest_roblox_client_version().ok();
                    let res = win_engine::update_roblox_client(latest.as_deref());
                    let _ = tx_u.send(WorkerMsg::RobloxClientUpdateDone {
                        result: res,
                        latest_version: latest,
                    });
                    macroquad::window::miniquad::window::schedule_update();
                });
            }
        }
        if button(ui, fonts, rescan_r, "Reescanear", Theme::CYAN, false) {
            self.refresh_system();
            if !self.is_sandboxed() {
                let tx_v = self.worker_tx.clone();
                thread::spawn(move || {
                    let latest = roblox_api::fetch_latest_roblox_client_version().ok();
                    let _ = tx_v.send(WorkerMsg::RobloxVersionChecked(latest));
                    macroquad::window::miniquad::window::schedule_update();
                });
            }
            self.notify(
                &format!("{} instalação(ões) encontrada(s).", self.installs.len()),
                false,
            );
        }

        let run_y = det_r.y + det_h + 12.0;
        let item_h = if compact { 86.0 } else { 52.0 };
        let item_gap = 8.0;
        let hdr_toolbar_h = if compact { 126.0 } else { 92.0 };
        let natural_list_h = if self.instances.is_empty() {
            96.0
        } else {
            (self.instances.len() as f32) * (item_h + item_gap) + 18.0
        };
        let min_fill_h = (area.y + area.h - run_y).max(240.0);
        // Expand card naturally to hold all instances so tab scrolling reaches every single open account!
        let run_h = (hdr_toolbar_h + natural_list_h).max(min_fill_h);
        let run_r = Rect::new(area.x, run_y, area.w, run_h);
        draw_card(run_r, Theme::BG_CARD, Theme::BORDER);

        fonts.text(
            &truncate_for_width(
                fonts,
                &format!("Instâncias Roblox em Execução ({})", self.instances.len()),
                run_r.w - 160.0,
                16,
            ),
            run_r.x + 18.0,
            run_r.y + 26.0,
            16,
            Theme::TEXT_PRIMARY,
            true,
        );
        let close_all_r = Rect::new(run_r.x + run_r.w - 134.0, run_r.y + 10.0, 118.0, 28.0);
        if button(ui, fonts, close_all_r, "Fechar Todas", Theme::ROSE, false) {
            if self.cli.demo_mode {
                self.notify("Modo demonstração: simulação de fechar todas as instâncias.", false);
            } else {
                let pids: Vec<u32> = self.instances.iter().map(|i| i.pid).collect();
                for pid in pids {
                    let _ = win_engine::close_instance(pid);
                }
                self.refresh_system();
                self.notify(
                    "Comando de encerramento enviado para todas as instâncias.",
                    false,
                );
            }
        }

        // Batch Actions Toolbar: Tile | Minimize All | Restore All | Compact 480x320 | Low CPU All
        let tb_y = run_r.y + 46.0;
        let sep_y = run_r.y + hdr_toolbar_h - 6.0;
        let btn_defs: [(&str, Color, usize); 5] = [
            ("Organizar em Grade", Theme::CYAN, 0),
            ("Minimizar Todas", Theme::TEXT_SECONDARY, 1),
            ("Restaurar Todas", Theme::EMERALD, 2),
            ("Compactar 480x320", Theme::INDIGO, 3),
            ("CPU Baixa Todas", Theme::AMBER, 4),
        ];
        let cols_tb = if compact { 3usize } else { 5usize };
        let gap_tb = 8.0;
        let bw_tb = (run_r.w - 36.0 - gap_tb * ((cols_tb - 1) as f32)) / (cols_tb as f32);
        let mut batch_act: Option<usize> = None;
        for (idx_b, (lbl, col, act_id)) in btn_defs.iter().enumerate() {
            let r_i = idx_b / cols_tb;
            let c_i = idx_b % cols_tb;
            let br = Rect::new(
                run_r.x + 18.0 + (c_i as f32) * (bw_tb + gap_tb),
                tb_y + (r_i as f32) * 34.0,
                bw_tb,
                28.0,
            );
            if button(ui, fonts, br, lbl, *col, false) {
                batch_act = Some(*act_id);
            }
        }
        if let Some(act_id) = batch_act {
            if self.cli.demo_mode {
                self.notify("Modo demonstração: ação em lote simulada com sucesso.", false);
            } else {
                match act_id {
                    0 => {
                        let n = win_engine::tile_roblox_windows(&self.instances);
                        self.notify(&format!("{} janela(s) organizada(s) na tela.", n), false);
                    }
                    1 => {
                        let n = win_engine::minimize_all_roblox_windows(&self.instances);
                        self.notify(&format!("{} janela(s) minimizada(s).", n), false);
                    }
                    2 => {
                        let n = win_engine::restore_all_roblox_windows(&self.instances);
                        self.notify(&format!("{} janela(s) restaurada(s).", n), false);
                    }
                    3 => {
                        let n = win_engine::resize_all_roblox_windows(&self.instances, 480, 320);
                        for inst in &self.instances {
                            self.resized_pids.insert(inst.pid, (480, 320));
                        }
                        self.notify(&format!("{} janela(s) compactada(s) em 480x320.", n), false);
                    }
                    _ => {
                        let mut ok_n = 0usize;
                        for inst in &self.instances {
                            if win_engine::apply_process_eco_mode(inst.pid, false, true).is_ok() {
                                ok_n += 1;
                            }
                        }
                        self.refresh_system();
                        self.notify(&format!("CPU baixa aplicada em {} instância(s).", ok_n), false);
                    }
                }
            }
        }

        draw_line(
            run_r.x + 14.0,
            sep_y,
            run_r.x + run_r.w - 14.0,
            sep_y,
            1.0,
            Theme::BORDER,
        );

        if self.instances.is_empty() {
            fonts.text(
                &truncate_for_width(
                    fonts,
                    "Nenhuma janela RobloxPlayerBeta.exe aberta no momento.",
                    run_r.w - 36.0,
                    14,
                ),
                run_r.x + 18.0,
                sep_y + 32.0,
                14,
                Theme::TEXT_MUTED,
                false,
            );
            fonts.text(
                &truncate_for_width(
                    fonts,
                    "Selecione contas na aba 'Contas & Login' e clique em 'Abrir Selecionadas'.",
                    run_r.w - 36.0,
                    13,
                ),
                run_r.x + 18.0,
                sep_y + 56.0,
                13,
                Theme::TEXT_SECONDARY,
                false,
            );
        } else {
            let mut y = sep_y + 12.0;
            let mut close_pid: Option<u32> = None;
            let mut min_hwnd: Option<(isize, String)> = None;
            let mut toggle_prio: Option<(u32, bool)> = None;
            let mut highlight_target: Option<(u32, isize, String, String)> = None;

            for inst in &self.instances {
                let is_hl = self.is_window_highlighted(inst.pid);
                let rr = Rect::new(run_r.x + 14.0, y, run_r.w - 28.0, item_h);
                draw_card(
                    rr,
                    Theme::BG_CARD_ALT,
                    if is_hl { Theme::EMERALD } else { Theme::BORDER },
                );
                let short_lbl = self.window_short_label(inst);
                let inst_label = match &inst.linked_account {
                    Some(_) => short_lbl.clone(),
                    None => format!("{} — {}", short_lbl, inst.title),
                };
                let sub_line = format!("PID {}  •  {}", inst.pid, inst.exe_path);
                let lbl_w = if compact {
                    rr.w - 24.0
                } else {
                    (rr.w - 356.0).max(120.0)
                };
                fonts.text(
                    &truncate_for_width(fonts, &inst_label, lbl_w, 14),
                    rr.x + 12.0,
                    rr.y + 22.0,
                    14,
                    Theme::TEXT_PRIMARY,
                    true,
                );
                fonts.text(
                    &truncate_for_width(fonts, &sub_line, lbl_w, 12),
                    rr.x + 12.0,
                    rr.y + 40.0,
                    12,
                    Theme::TEXT_MUTED,
                    false,
                );

                let (b_focus, b_min, b_prio, b_close) = if compact {
                    let bw = (rr.w - 42.0) / 4.0;
                    let by = rr.y + 50.0;
                    (
                        Rect::new(rr.x + 12.0, by, bw, 28.0),
                        Rect::new(rr.x + 18.0 + bw, by, bw, 28.0),
                        Rect::new(rr.x + 24.0 + bw * 2.0, by, bw, 28.0),
                        Rect::new(rr.x + 30.0 + bw * 3.0, by, bw, 28.0),
                    )
                } else {
                    let bc = Rect::new(rr.x + rr.w - 78.0, rr.y + 10.0, 66.0, 32.0);
                    let bp = Rect::new(bc.x - 110.0, rr.y + 10.0, 104.0, 32.0);
                    let bmin = Rect::new(bp.x - 62.0, rr.y + 10.0, 56.0, 32.0);
                    let bf = Rect::new(bmin.x - 88.0, rr.y + 10.0, 82.0, 32.0);
                    (bf, bmin, bp, bc)
                };

                if button(
                    ui,
                    fonts,
                    b_focus,
                    if is_hl { "Mostrando" } else { "Mostrar" },
                    Theme::EMERALD,
                    is_hl,
                ) {
                    highlight_target = Some((
                        inst.pid,
                        inst.hwnd,
                        short_lbl.clone(),
                        self.window_badge_label(inst),
                    ));
                }
                if button(ui, fonts, b_min, "Min.", Theme::TEXT_SECONDARY, false) {
                    min_hwnd = Some((inst.hwnd, short_lbl.clone()));
                }
                if button(
                    ui,
                    fonts,
                    b_prio,
                    if inst.low_priority {
                        "CPU: Baixa"
                    } else {
                        "CPU: Normal"
                    },
                    Theme::AMBER,
                    false,
                ) {
                    toggle_prio = Some((inst.pid, !inst.low_priority));
                }
                if button(ui, fonts, b_close, "Fechar", Theme::ROSE, false) {
                    close_pid = Some(inst.pid);
                }
                y += item_h + item_gap;
            }

            if let Some((pid, hwnd, short_lbl, badge_lbl)) = highlight_target {
                win_engine::highlight_and_focus_window(hwnd, &badge_lbl);
                self.highlighted_window = Some((pid, Instant::now()));
                self.notify(
                    &format!("Mostrando {} com borda verde.", short_lbl),
                    false,
                );
            }
            if let Some((hwnd, short_lbl)) = min_hwnd {
                if !self.cli.demo_mode {
                    win_engine::minimize_window(hwnd);
                }
                self.notify(&format!("{} minimizada.", short_lbl), false);
            }

            if let Some((pid, low)) = toggle_prio {
                if self.cli.demo_mode {
                    if let Some(inst) = self.instances.iter_mut().find(|i| i.pid == pid) {
                        inst.low_priority = low;
                    }
                    self.notify("Prioridade de CPU ajustada.", false);
                } else {
                    match win_engine::set_process_low_priority(pid, low) {
                        Ok(_) => {
                            self.refresh_system();
                            self.notify("Prioridade de CPU ajustada.", false);
                        }
                        Err(e) => self.notify(&e, true),
                    }
                }
            }
            if let Some(pid) = close_pid {
                if self.cli.demo_mode {
                    self.notify("Modo demonstração: encerramento simulado.", false);
                } else {
                    match win_engine::close_instance(pid) {
                        Ok(_) => {
                            self.refresh_system();
                            self.notify(&format!("Instância PID {} encerrada.", pid), false);
                        }
                        Err(e) => self.notify(&e, true),
                    }
                }
            }
        }
        (run_r.y + run_r.h) - area.y
    }

    fn draw_fps_tab(
        &mut self,
        ui: &mut UiState,
        fonts: &UiFonts,
        area: Rect,
        clip: Option<&str>,
    ) -> f32 {
        let compact = area.w < 720.0;
        let left_r = if compact {
            Rect::new(area.x, area.y, area.w, 616.0)
        } else {
            let left_w = area.w * 0.54;
            Rect::new(area.x, area.y, left_w, area.h.max(596.0))
        };
        draw_card(left_r, Theme::BG_CARD, Theme::BORDER);

        fonts.text(
            &truncate_for_width(fonts, "Limitador e Desbloqueador de FPS", left_r.w - 36.0, 18),
            left_r.x + 18.0,
            left_r.y + 28.0,
            18,
            Theme::TEXT_PRIMARY,
            true,
        );
        fonts.text(
            &truncate_for_width(
                fonts,
                "Define o limite de FPS no Roblox para economizar GPU/CPU ou liberar quadros.",
                left_r.w - 36.0,
                12,
            ),
            left_r.x + 18.0,
            left_r.y + 48.0,
            12,
            Theme::TEXT_SECONDARY,
            false,
        );

        let mut dirty = false;
        let mut cy = left_r.y + 68.0;

        if toggle_switch(
            ui,
            fonts,
            left_r.x + 18.0,
            cy,
            left_r.w - 36.0,
            "Ativar Controle de FPS",
            Some("Aplica o limite alvo ao salvar nas configurações do Roblox"),
            &mut self.state.fps_settings.enabled,
            Theme::EMERALD,
        ) {
            dirty = true;
        }
        cy += 58.0;

        let box_r = Rect::new(left_r.x + 18.0, cy, left_r.w - 36.0, 84.0);
        draw_card(box_r, Theme::BG_INPUT, Theme::BORDER);
        let fps_display = if self.state.fps_settings.target_fps >= 999 {
            "ILIMITADO (999)".to_string()
        } else {
            format!("{} FPS", self.state.fps_settings.target_fps)
        };
        fonts.text(
            &truncate_for_width(fonts, &fps_display, box_r.w - 36.0, 30),
            box_r.x + 18.0,
            box_r.y + 42.0,
            30,
            Theme::CYAN,
            true,
        );
        let frame_ms = 1000.0 / (self.state.fps_settings.target_fps.max(1) as f32);
        let fps_hint = match self.state.fps_settings.target_fps {
            0..=15 => "Ultra economia — ideal para várias contas AFK",
            16..=30 => "Baixo consumo — ótimo para múltiplas janelas",
            31..=60 => "Equilíbrio clássico — leve na maioria dos PCs",
            61..=144 => "Alta fluidez — ideal para monitores 120/144 Hz",
            _ => "Competitivo — máxima taxa de quadros",
        };
        fonts.text(
            &truncate_for_width(
                fonts,
                &format!("Tempo por quadro: {:.1} ms  •  {}", frame_ms, fps_hint),
                box_r.w - 36.0,
                12,
            ),
            box_r.x + 18.0,
            box_r.y + 68.0,
            12,
            Theme::TEXT_SECONDARY,
            false,
        );
        cy += 98.0;

        let mut fps_val = self.state.fps_settings.target_fps.clamp(5, 240) as f32;
        if slider_f32(
            ui,
            fonts,
            Rect::new(left_r.x + 18.0, cy, left_r.w - 36.0, 44.0),
            "Ajuste fino de FPS (5 a 240)",
            &format!("{} FPS", self.state.fps_settings.target_fps),
            &mut fps_val,
            5.0,
            240.0,
            Theme::CYAN,
        ) {
            self.state.fps_settings.target_fps = fps_val.round() as u32;
            self.input_global_fps = self.state.fps_settings.target_fps.to_string();
            dirty = true;
        }
        cy += 54.0;

        fonts.text(
            "Presets Rápidos:",
            left_r.x + 18.0,
            cy + 14.0,
            14,
            Theme::TEXT_SECONDARY,
            true,
        );
        cy += 24.0;

        let presets: [(u32, &str); 8] = [
            (10, "10 Eco AFK"),
            (24, "24 Leve"),
            (30, "30 Multi"),
            (60, "60 Padrão"),
            (120, "120 Fluido"),
            (144, "144 Hz"),
            (240, "240 Hz"),
            (999, "Ilimitado"),
        ];
        let cols = if compact { 2usize } else { 4usize };
        let gap = 8.0;
        let inner_grid_w = left_r.w - 36.0;
        let bw = ((inner_grid_w - gap * ((cols - 1) as f32)) / (cols as f32)).max(64.0);
        for (i, (val, lbl)) in presets.iter().enumerate() {
            let row = i / cols;
            let col = i % cols;
            let px = left_r.x + 18.0 + (col as f32) * (bw + gap);
            let py = cy + (row as f32) * 36.0;
            let selected = self.state.fps_settings.target_fps == *val;
            if button(
                ui,
                fonts,
                Rect::new(px, py, bw, 30.0),
                lbl,
                if selected {
                    Theme::CYAN
                } else {
                    Theme::TEXT_SECONDARY
                },
                selected,
            ) {
                self.state.fps_settings.target_fps = *val;
                self.state.fps_settings.enabled = true;
                self.input_global_fps = val.to_string();
                if *val > 240 {
                    self.state.fps_settings.unlock_above_240 = true;
                }
                dirty = true;
            }
        }
        let preset_rows = (presets.len() + cols - 1) / cols;
        cy += (preset_rows as f32) * 36.0 + 8.0;

        // Custom typed global FPS input (5..999)
        let inner_w = left_r.w - 36.0;
        let lbl_w = 152.0;
        let btn_w = 84.0;
        let in_w = (inner_w - lbl_w - btn_w - 14.0).max(76.0);
        fonts.text(
            "FPS Personalizado:",
            left_r.x + 18.0,
            cy + 20.0,
            13,
            Theme::TEXT_SECONDARY,
            true,
        );
        if text_input(
            ui,
            fonts,
            "global_fps_input",
            Rect::new(left_r.x + 18.0 + lbl_w, cy, in_w, 30.0),
            "Digite (5 a 999)...",
            &mut self.input_global_fps,
            false,
            clip,
        ) {
            self.input_global_fps.retain(|c| c.is_ascii_digit());
            if self.input_global_fps.len() > 4 {
                self.input_global_fps.truncate(4);
            }
        }
        let enter_glob_fps = ui.active_input.as_deref() == Some("global_fps_input")
            && is_key_pressed(KeyCode::Enter);
        let apply_glob_btn = Rect::new(left_r.x + 18.0 + lbl_w + in_w + 8.0, cy, btn_w, 30.0);
        if button(ui, fonts, apply_glob_btn, "Definir", Theme::CYAN, false) || enter_glob_fps {
            if let Ok(v) = self.input_global_fps.trim().parse::<u32>() {
                let clamped = v.clamp(5, 999);
                self.state.fps_settings.target_fps = clamped;
                self.state.fps_settings.enabled = true;
                self.input_global_fps = clamped.to_string();
                if clamped > 240 {
                    self.state.fps_settings.unlock_above_240 = true;
                }
                dirty = true;
                self.notify(
                    &format!("Limite geral definido para {} FPS.", clamped),
                    false,
                );
            }
        }
        cy += 42.0;

        if toggle_switch(
            ui,
            fonts,
            left_r.x + 18.0,
            cy,
            left_r.w - 36.0,
            "Desbloquear teto acima de 240 FPS",
            Some("Define FFlagTaskSchedulerLimitTargetFpsTo2402 = false"),
            &mut self.state.fps_settings.unlock_above_240,
            Theme::INDIGO,
        ) {
            dirty = true;
        }
        cy += 50.0;

        if toggle_switch(
            ui,
            fonts,
            left_r.x + 18.0,
            cy,
            left_r.w - 36.0,
            "Prioridade de CPU reduzida em segundo plano",
            Some("Mantém janelas extras em BELOW_NORMAL sem afetar a janela ativa"),
            &mut self.state.fps_settings.low_cpu_background,
            Theme::AMBER,
        ) {
            dirty = true;
        }

        let apply_r = Rect::new(
            left_r.x + 18.0,
            left_r.y + left_r.h - 52.0,
            left_r.w - 36.0,
            38.0,
        );
        if button(
            ui,
            fonts,
            apply_r,
            "Aplicar Limite de FPS no Roblox Agora",
            Theme::EMERALD,
            true,
        ) {
            match roblox_config::save_fastflags_only(
                &self.installs,
                &self.state.roblox_settings,
                &self.state.fps_settings,
            ) {
                Ok(p) => self.notify(&format!("FPS aplicado em {}", p), false),
                Err(e) => self.notify(&e, true),
            }
        }

        let right_r = if compact {
            Rect::new(area.x, left_r.y + left_r.h + 14.0, area.w, 520.0)
        } else {
            let right_w = area.w - left_r.w - 16.0;
            Rect::new(left_r.x + left_r.w + 16.0, area.y, right_w, left_r.h)
        };
        draw_card(right_r, Theme::BG_CARD, Theme::BORDER);
        fonts.text(
            &truncate_for_width(
                fonts,
                "Estimativa Ajustada ao Seu PC",
                right_r.w - 36.0,
                16,
            ),
            right_r.x + 18.0,
            right_r.y + 26.0,
            16,
            Theme::TEXT_PRIMARY,
            true,
        );

        let snap = self.perf_engine.snapshot();
        let cpu_threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(8);
        let active_n = self
            .instances
            .len()
            .max(self.state.accounts.iter().filter(|a| a.selected).count())
            .max(1);
        let sim_n = if self.fps_preview_single { 1 } else { active_n };
        let est = perf_monitor::estimate_pc_load(
            &snap,
            cpu_threads,
            self.state.fps_settings.target_fps,
            sim_n,
            self.state.roblox_settings.resolution,
            self.state.roblox_settings.disable_shadows,
            self.state.roblox_settings.low_textures,
            self.state.roblox_settings.disable_post_fx,
        );

        // Detected PC Hardware summary strip
        let hw_r = Rect::new(right_r.x + 18.0, right_r.y + 38.0, right_r.w - 36.0, 42.0);
        draw_card(
            hw_r,
            Theme::mix(Theme::BG_INPUT, Theme::CYAN, 0.06),
            Theme::mix(Theme::BORDER, Theme::CYAN, 0.30),
        );
        let hw_line1 = format!(
            "{} ({}T)  •  {:.0} GB RAM",
            snap.cpu_name, est.cpu_threads, est.ram_total_gb
        );
        let hw_line2 = format!("{}  ({})", snap.gpu_name, est.gpu_tier_label);
        fonts.text(
            &truncate_for_width(fonts, &hw_line1, hw_r.w - 20.0, 11),
            hw_r.x + 10.0,
            hw_r.y + 16.0,
            11,
            Theme::TEXT_PRIMARY,
            true,
        );
        fonts.text(
            &truncate_for_width(fonts, &hw_line2, hw_r.w - 20.0, 11),
            hw_r.x + 10.0,
            hw_r.y + 33.0,
            11,
            Theme::CYAN,
            false,
        );

        // FPS Chart with subtle smooth area fill
        let chart_r = Rect::new(right_r.x + 18.0, hw_r.y + hw_r.h + 10.0, right_r.w - 36.0, 128.0);
        draw_card(chart_r, Theme::BG_INPUT, Theme::BORDER);

        for ref_fps in [30.0f32, 60.0, 120.0, 240.0] {
            let y = chart_r.y + chart_r.h - 12.0 - (ref_fps / 250.0) * (chart_r.h - 24.0);
            draw_line(
                chart_r.x + 8.0,
                y,
                chart_r.x + chart_r.w - 8.0,
                y,
                1.0,
                Color::new(0.18, 0.24, 0.35, 0.65),
            );
            fonts.text(
                &format!("{}", ref_fps as u32),
                chart_r.x + 10.0,
                y - 3.0,
                10,
                Theme::TEXT_MUTED,
                false,
            );
        }

        let live_chart_src = if !self.instances.is_empty() && snap.fps_hist.len() > 2 {
            &snap.fps_hist
        } else {
            &self.fps_history
        };
        if live_chart_src.len() > 1 {
            let base_y = chart_r.y + chart_r.h - 12.0;
            let step_x = (chart_r.w - 46.0) / (live_chart_src.len() - 1) as f32;
            let fill_col = Color::new(Theme::CYAN.r, Theme::CYAN.g, Theme::CYAN.b, 0.14);
            for i in 0..live_chart_src.len() - 1 {
                let v1 = live_chart_src[i].min(245.0);
                let v2 = live_chart_src[i + 1].min(245.0);
                let x1 = chart_r.x + 36.0 + i as f32 * step_x;
                let x2 = chart_r.x + 36.0 + (i + 1) as f32 * step_x;
                let y1 = base_y - (v1 / 250.0) * (chart_r.h - 24.0);
                let y2 = base_y - (v2 / 250.0) * (chart_r.h - 24.0);
                draw_triangle(vec2(x1, base_y), vec2(x1, y1), vec2(x2, y2), fill_col);
                draw_triangle(vec2(x1, base_y), vec2(x2, y2), vec2(x2, base_y), fill_col);
                draw_line(x1, y1, x2, y2, 2.2, Theme::CYAN);
            }
        }
        let chart_badge = if !self.instances.is_empty() && snap.fps_hist.len() > 2 {
            "FPS Real (ETW)"
        } else {
            "Alvo de FPS"
        };
        let cbw = fonts.measure(chart_badge, 10, true).width;
        fonts.text(
            chart_badge,
            chart_r.x + chart_r.w - cbw - 10.0,
            chart_r.y + 15.0,
            10,
            Theme::TEXT_MUTED,
            true,
        );

        // Header + [1 conta] / [N contas] toggle
        let mut info_y = chart_r.y + chart_r.h + 18.0;
        let toggle_w = 136.0;
        let fps_lbl_s = if self.state.fps_settings.target_fps >= 999 {
            "Ilimitado".to_string()
        } else {
            format!("{} FPS", self.state.fps_settings.target_fps)
        };
        let sim_hdr = format!("Simulação ({}x a {}):", sim_n, fps_lbl_s);
        fonts.text(
            &truncate_for_width(
                fonts,
                &sim_hdr,
                (right_r.w - 36.0 - toggle_w - 8.0).max(90.0),
                14,
            ),
            right_r.x + 18.0,
            info_y + 2.0,
            14,
            Theme::TEXT_PRIMARY,
            true,
        );
        if active_n > 1 {
            let b1_r = Rect::new(right_r.x + right_r.w - 18.0 - toggle_w, info_y - 13.0, 64.0, 22.0);
            let bn_r = Rect::new(b1_r.x + 68.0, info_y - 13.0, 68.0, 22.0);
            if button(
                ui,
                fonts,
                b1_r,
                "1 conta",
                if self.fps_preview_single { Theme::CYAN } else { Theme::TEXT_MUTED },
                self.fps_preview_single,
            ) {
                self.fps_preview_single = true;
            }
            let n_lbl = format!("{} contas", active_n);
            if button(
                ui,
                fonts,
                bn_r,
                &n_lbl,
                if !self.fps_preview_single { Theme::CYAN } else { Theme::TEXT_MUTED },
                !self.fps_preview_single,
            ) {
                self.fps_preview_single = false;
            }
        }
        info_y += 18.0;

        // Per-instance concise baseline line
        let per_line = format!(
            "Por janela a {}: ~{:.0}% CPU  •  ~{:.0}% GPU  •  ~{:.1} GB RAM",
            fps_lbl_s, est.per_inst_cpu_pct, est.per_inst_gpu_pct, est.per_inst_ram_gb
        );
        fonts.text(
            &truncate_for_width(fonts, &per_line, right_r.w - 36.0, 11),
            right_r.x + 18.0,
            info_y,
            11,
            Theme::TEXT_SECONDARY,
            false,
        );
        info_y += 12.0;

        // 3 separate hardware-adjusted progress bars: CPU, GPU, RAM
        let bar_w = right_r.w - 36.0;
        let ram_pct = ((est.total_ram_gb / est.ram_total_gb.max(1.0)) * 100.0).clamp(0.0, 100.0);
        let metric_rows: [(&str, f32, String, Color); 3] = [
            (
                "CPU estimada",
                est.total_cpu_pct,
                format!("~{:.0}%", est.total_cpu_pct),
                if est.total_cpu_pct < 55.0 {
                    Theme::EMERALD
                } else if est.total_cpu_pct < 82.0 {
                    Theme::AMBER
                } else {
                    Theme::ROSE
                },
            ),
            (
                "GPU estimada",
                est.total_gpu_pct,
                format!("~{:.0}%", est.total_gpu_pct),
                if est.total_gpu_pct < 55.0 {
                    Theme::CYAN
                } else if est.total_gpu_pct < 82.0 {
                    Theme::AMBER
                } else {
                    Theme::ROSE
                },
            ),
            (
                "RAM estimada",
                ram_pct,
                format!("~{:.1} / {:.0} GB", est.total_ram_gb, est.ram_total_gb),
                if ram_pct < 65.0 {
                    Theme::INDIGO
                } else if ram_pct < 85.0 {
                    Theme::AMBER
                } else {
                    Theme::ROSE
                },
            ),
        ];
        for (mlbl, pct, val_s, col) in metric_rows {
            let vm = fonts.measure(&val_s, 12, true);
            fonts.text(mlbl, right_r.x + 18.0, info_y + 13.0, 12, Theme::TEXT_SECONDARY, false);
            fonts.text(
                &val_s,
                right_r.x + right_r.w - 18.0 - vm.width,
                info_y + 13.0,
                12,
                col,
                true,
            );
            let br = Rect::new(right_r.x + 18.0, info_y + 18.0, bar_w, 9.0);
            draw_rounded_rect(br, 4.5, Theme::BG_INPUT);
            let fw = (br.w * (pct.clamp(0.0, 100.0) / 100.0)).max(6.0);
            draw_rounded_rect(Rect::new(br.x, br.y, fw, br.h), 4.5, col);
            info_y += 34.0;
        }

        // Live real-time readout when Roblox is open
        if !self.instances.is_empty() && (snap.cpu_pct > 0.0 || snap.gpu_pct.is_some()) {
            let gpu_real = snap
                .gpu_pct
                .map(|g| format!("{:.0}%", g))
                .unwrap_or_else(|| "—".to_string());
            let live_txt = format!(
                "Medição real agora ({} aberta(s)): CPU {:.0}% • GPU {} • RAM {:.1} GB",
                self.instances.len(),
                snap.cpu_pct,
                gpu_real,
                snap.ram_used_gb
            );
            fonts.text(
                &truncate_for_width(fonts, &live_txt, right_r.w - 36.0, 11),
                right_r.x + 18.0,
                info_y + 8.0,
                11,
                Theme::EMERALD,
                true,
            );
            info_y += 18.0;
        }

        let tip_y = info_y + 6.0;
        let tip_r = Rect::new(
            right_r.x + 18.0,
            tip_y,
            right_r.w - 36.0,
            (right_r.y + right_r.h - tip_y - 16.0).max(106.0),
        );
        draw_card(tip_r, Theme::BG_CARD_ALT, Theme::BORDER);
        let tw = tip_r.w - 28.0;
        fonts.text(
            "Capacidade Recomendada para o Seu PC",
            tip_r.x + 14.0,
            tip_r.y + 20.0,
            13,
            Theme::TEXT_PRIMARY,
            true,
        );
        fonts.text(
            &truncate_for_width(
                fonts,
                &format!(
                    "• 60 FPS: suporta até ~{} conta(s) simultânea(s).",
                    est.max_recommended_60fps
                ),
                tw,
                12,
            ),
            tip_r.x + 14.0,
            tip_r.y + 42.0,
            12,
            Theme::TEXT_SECONDARY,
            false,
        );
        fonts.text(
            &truncate_for_width(
                fonts,
                &format!(
                    "• 24 FPS Eco (480p): suporta até ~{} conta(s) em AFK.",
                    est.max_recommended_eco
                ),
                tw,
                12,
            ),
            tip_r.x + 14.0,
            tip_r.y + 62.0,
            12,
            Theme::TEXT_SECONDARY,
            false,
        );
        fonts.text(
            &truncate_for_width(
                fonts,
                "• Em 'Contas -> Config', ajuste FPS individual por conta.",
                tw,
                11,
            ),
            tip_r.x + 14.0,
            tip_r.y + 82.0,
            11,
            Theme::TEXT_MUTED,
            false,
        );

        if dirty {
            self.save_if_interactive();
        }
        (right_r.y + right_r.h) - area.y
    }

    fn draw_roblox_config_tab(
        &mut self,
        ui: &mut UiState,
        fonts: &UiFonts,
        area: Rect,
        clip: Option<&str>,
    ) -> f32 {
        let compact = area.w < 840.0;

        // Top Sub-Tab Switcher Card: Config. Gerais | Meus Perfis (N) | Criar / Editar
        let sub_h = if compact { 96.0 } else { 58.0 };
        let sub_r = Rect::new(area.x, area.y, area.w, sub_h);
        draw_card(sub_r, Theme::BG_CARD, Theme::BORDER);

        let is_gen = self.config_subtab == ConfigSubTab::General;
        let is_list = self.config_subtab == ConfigSubTab::ProfilesList;
        let is_edit = self.config_subtab == ConfigSubTab::ProfileEditor;
        let prof_cnt = self.state.saved_config_profiles.len();
        let list_tab_lbl = format!("Meus Perfis ({})", prof_cnt);

        if compact {
            fonts.text(
                "Configurações do Roblox",
                sub_r.x + 14.0,
                sub_r.y + 24.0,
                16,
                Theme::TEXT_PRIMARY,
                true,
            );
            let gap = 6.0;
            let bw = (sub_r.w - 28.0 - gap * 2.0) / 3.0;
            if button(
                ui,
                fonts,
                Rect::new(sub_r.x + 14.0, sub_r.y + 44.0, bw, 36.0),
                "Config. Gerais",
                if is_gen { Theme::CYAN } else { Theme::TEXT_SECONDARY },
                is_gen,
            ) {
                self.config_subtab = ConfigSubTab::General;
                self.tab_scroll = 0.0;
            }
            if button(
                ui,
                fonts,
                Rect::new(sub_r.x + 14.0 + bw + gap, sub_r.y + 44.0, bw, 36.0),
                "+ Criar / Editar",
                if is_edit { Theme::EMERALD } else { Theme::TEXT_SECONDARY },
                is_edit,
            ) {
                self.config_subtab = ConfigSubTab::ProfileEditor;
                self.tab_scroll = 0.0;
            }
            if button(
                ui,
                fonts,
                Rect::new(sub_r.x + 14.0 + (bw + gap) * 2.0, sub_r.y + 44.0, bw, 36.0),
                &list_tab_lbl,
                if is_list { Theme::INDIGO } else { Theme::TEXT_SECONDARY },
                is_list,
            ) {
                self.config_subtab = ConfigSubTab::ProfilesList;
                self.tab_scroll = 0.0;
            }
        } else {
            let b3_w = 148.0;
            let b2_w = 142.0;
            let b1_w = 132.0;
            let b3_r = Rect::new(sub_r.x + sub_r.w - b3_w - 14.0, sub_r.y + 12.0, b3_w, 34.0);
            let b2_r = Rect::new(b3_r.x - b2_w - 8.0, sub_r.y + 12.0, b2_w, 34.0);
            let b1_r = Rect::new(b2_r.x - b1_w - 8.0, sub_r.y + 12.0, b1_w, 34.0);
            let txt_max_w = (b1_r.x - sub_r.x - 28.0).max(120.0);

            fonts.text(
                "Configurações do Roblox",
                sub_r.x + 18.0,
                sub_r.y + 26.0,
                17,
                Theme::TEXT_PRIMARY,
                true,
            );
            let sub_desc = if is_gen {
                "Ajustes globais do jogo, FastFlags, volume, sensibilidade e Dark Mode."
            } else if is_list {
                "Veja, edite, duplique ou aplique os seus perfis salvos nas contas."
            } else {
                "Monte ou personalize todas as opções de um perfil reutilizável."
            };
            fonts.text(
                &truncate_for_width(fonts, sub_desc, txt_max_w, 11),
                sub_r.x + 18.0,
                sub_r.y + 44.0,
                11,
                Theme::TEXT_MUTED,
                false,
            );
            if button(
                ui,
                fonts,
                b1_r,
                "Config. Gerais",
                if is_gen { Theme::CYAN } else { Theme::TEXT_SECONDARY },
                is_gen,
            ) {
                self.config_subtab = ConfigSubTab::General;
                self.tab_scroll = 0.0;
            }
            if button(
                ui,
                fonts,
                b2_r,
                "+ Criar / Editar",
                if is_edit { Theme::EMERALD } else { Theme::TEXT_SECONDARY },
                is_edit,
            ) {
                self.config_subtab = ConfigSubTab::ProfileEditor;
                self.tab_scroll = 0.0;
            }
            if button(
                ui,
                fonts,
                b3_r,
                &list_tab_lbl,
                if is_list { Theme::INDIGO } else { Theme::TEXT_SECONDARY },
                is_list,
            ) {
                self.config_subtab = ConfigSubTab::ProfilesList;
                self.tab_scroll = 0.0;
            }
        }

        let body_area = Rect::new(
            area.x,
            sub_r.y + sub_h + 12.0,
            area.w,
            (area.h - sub_h - 12.0).max(400.0),
        );

        if self.config_subtab == ConfigSubTab::ProfilesList {
            let h_used = self.draw_profiles_list_subtab(ui, fonts, body_area);
            return (body_area.y + h_used) - area.y;
        }
        if self.config_subtab == ConfigSubTab::ProfileEditor {
            let h_used = self.draw_config_profiles_subtab(ui, fonts, body_area, clip);
            return (body_area.y + h_used) - area.y;
        }

        let bar_h = if compact { 96.0 } else { 62.0 };
        let bar_r = Rect::new(body_area.x, body_area.y, body_area.w, bar_h);
        draw_card(bar_r, Theme::BG_CARD, Theme::BORDER);

        let mut dirty = false;
        let (b_farm, b_bal, b_max, clr_ff_r, load_r, save_r) = if compact {
            let bw = (bar_r.w - 40.0) / 3.0;
            let r1 = bar_r.y + 12.0;
            let r2 = bar_r.y + 52.0;
            (
                Rect::new(bar_r.x + 12.0, r1, bw, 32.0),
                Rect::new(bar_r.x + 20.0 + bw, r1, bw, 32.0),
                Rect::new(bar_r.x + 28.0 + bw * 2.0, r1, bw, 32.0),
                Rect::new(bar_r.x + 12.0, r2, bw, 32.0),
                Rect::new(bar_r.x + 20.0 + bw, r2, bw, 32.0),
                Rect::new(bar_r.x + 28.0 + bw * 2.0, r2, bw, 32.0),
            )
        } else {
            fonts.text(
                "Presets:",
                bar_r.x + 14.0,
                bar_r.y + 36.0,
                14,
                Theme::TEXT_SECONDARY,
                true,
            );
            let sr = Rect::new(bar_r.x + bar_r.w - 166.0, bar_r.y + 14.0, 150.0, 34.0);
            let lr = Rect::new(sr.x - 134.0, bar_r.y + 14.0, 126.0, 34.0);
            let cr = Rect::new(lr.x - 134.0, bar_r.y + 14.0, 126.0, 34.0);
            (
                Rect::new(bar_r.x + 76.0, bar_r.y + 14.0, 106.0, 34.0),
                Rect::new(bar_r.x + 188.0, bar_r.y + 14.0, 102.0, 34.0),
                Rect::new(bar_r.x + 296.0, bar_r.y + 14.0, 122.0, 34.0),
                cr,
                lr,
                sr,
            )
        };

        if button(ui, fonts, b_farm, "Ultra Farm", Theme::AMBER, false) {
            self.state.roblox_settings.auto_quality = false;
            self.state.roblox_settings.graphics_quality = 1;
            self.state.roblox_settings.master_volume = 0.0;
            self.state.roblox_settings.fullscreen = false;
            self.state.roblox_settings.disable_shadows = true;
            self.state.roblox_settings.low_textures = true;
            self.state.roblox_settings.disable_post_fx = true;
            self.state.roblox_settings.disable_telemetry = true;
            self.state.roblox_settings.resolution = ResolutionPreset::Eco480;
            self.state.fps_settings.enabled = true;
            self.state.fps_settings.target_fps = 30;
            dirty = true;
            self.notify(
                "Preset 'Ultra Farm' carregado (480x320, clique em Salvar no Roblox).",
                false,
            );
        }
        if button(ui, fonts, b_bal, "Equilibrado", Theme::CYAN, false) {
            self.state.roblox_settings.auto_quality = false;
            self.state.roblox_settings.graphics_quality = 5;
            self.state.roblox_settings.master_volume = 0.5;
            self.state.roblox_settings.disable_shadows = false;
            self.state.roblox_settings.low_textures = false;
            self.state.roblox_settings.disable_post_fx = false;
            self.state.roblox_settings.resolution = ResolutionPreset::Hd720;
            self.state.fps_settings.target_fps = 60;
            dirty = true;
            self.notify("Preset 'Equilibrado' carregado (1280x720).", false);
        }
        if button(ui, fonts, b_max, "Qualidade Máx.", Theme::INDIGO, false) {
            self.state.roblox_settings.auto_quality = false;
            self.state.roblox_settings.graphics_quality = 10;
            self.state.roblox_settings.master_volume = 0.8;
            self.state.roblox_settings.disable_shadows = false;
            self.state.roblox_settings.low_textures = false;
            self.state.roblox_settings.disable_post_fx = false;
            self.state.roblox_settings.resolution = ResolutionPreset::FullHd1080;
            self.state.fps_settings.target_fps = 144;
            dirty = true;
            self.notify("Preset 'Qualidade Máxima' carregado (1920x1080).", false);
        }

        if button(ui, fonts, clr_ff_r, "Limpar Flags", Theme::ROSE, false) {
            if self.cli.demo_mode {
                self.notify("Modo demonstração: FastFlags limpas (simulação).", false);
            } else {
                match roblox_config::clear_fastflags_file(&self.installs) {
                    Ok(m) => self.notify(&m, false),
                    Err(e) => self.notify(&e, true),
                }
            }
        }
        if button(ui, fonts, load_r, "Ler do Roblox", Theme::CYAN, false) {
            if self.cli.demo_mode {
                self.notify("Modo demonstração: configurações carregadas (simulação).", false);
            } else {
                match roblox_config::load_from_roblox_files(
                    &self.installs,
                    &mut self.state.roblox_settings,
                    &mut self.state.fps_settings,
                ) {
                    Ok(m) => {
                        dirty = true;
                        self.notify(&m, false);
                    }
                    Err(e) => self.notify(&e, true),
                }
            }
        }
        if button(ui, fonts, save_r, "Salvar no Roblox", Theme::EMERALD, true) {
            if self.cli.demo_mode {
                self.notify("Modo demonstração: configurações salvas (simulação).", false);
            } else {
                let all_uids: Vec<u64> = self
                    .state
                    .accounts
                    .iter()
                    .filter(|a| !a.is_demo && a.user_id > 0)
                    .map(|a| a.user_id)
                    .collect();
                match roblox_config::save_all_roblox_settings(
                    &self.installs,
                    &self.state.roblox_settings,
                    &self.state.fps_settings,
                    &all_uids,
                ) {
                    Ok(m) => {
                        self.disk_shift_lock = roblox_config::read_disk_shift_lock_enabled();
                        if let Some(live) = roblox_config::read_live_game_xml_settings() {
                            self.last_seen_xml_mtime = live.modified_epoch_secs;
                            self.live_game_xml = live;
                        }
                        let dark_on = self.state.roblox_settings.dark_mode;
                        let cookies: Vec<String> = self
                            .state
                            .accounts
                            .iter()
                            .filter(|a| !a.is_demo && a.cookie_plain.len() >= 20)
                            .map(|a| a.cookie_plain.clone())
                            .collect();
                        if !cookies.is_empty() && !self.is_sandboxed() {
                            thread::spawn(move || {
                                for cookie in cookies {
                                    let _ = roblox_api::set_user_theme(&cookie, dark_on);
                                }
                            });
                        }
                        self.notify(&m, false);
                    }
                    Err(e) => self.notify(&e, true),
                }
            }
        }

        let cols_y = bar_r.y + bar_h + 12.0;
        let (left_r, right_r) = if compact {
            let lr = Rect::new(area.x, cols_y, area.w, 520.0);
            let rr = Rect::new(area.x, lr.y + lr.h + 12.0, area.w, 550.0);
            (lr, rr)
        } else {
            let cols_h = (area.y + area.h - cols_y).max(545.0);
            let col_w = (area.w - 16.0) * 0.5;
            (
                Rect::new(area.x, cols_y, col_w, cols_h),
                Rect::new(area.x + col_w + 16.0, cols_y, col_w, cols_h),
            )
        };

        draw_card(left_r, Theme::BG_CARD, Theme::BORDER);
        fonts.text(
            &truncate_for_width(fonts, "Configurações do Jogo (Offline)", left_r.w - 36.0, 16),
            left_r.x + 18.0,
            left_r.y + 26.0,
            16,
            Theme::TEXT_PRIMARY,
            true,
        );
        fonts.text(
            &truncate_for_width(
                fonts,
                "Edita GlobalBasicSettings_13.xml sem precisar abrir nenhum jogo.",
                left_r.w - 36.0,
                12,
            ),
            left_r.x + 18.0,
            left_r.y + 44.0,
            12,
            Theme::TEXT_MUTED,
            false,
        );

        let mut y = left_r.y + 62.0;
        if toggle_switch(
            ui,
            fonts,
            left_r.x + 18.0,
            y,
            left_r.w - 36.0,
            "Qualidade Gráfica Automática",
            None,
            &mut self.state.roblox_settings.auto_quality,
            Theme::CYAN,
        ) {
            dirty = true;
        }
        y += 38.0;

        let mut gq = self.state.roblox_settings.graphics_quality as f32;
        if slider_f32(
            ui,
            fonts,
            Rect::new(left_r.x + 18.0, y, left_r.w - 36.0, 42.0),
            "Nível Gráfico Manual (1 a 10)",
            &format!("Nível {}", self.state.roblox_settings.graphics_quality),
            &mut gq,
            1.0,
            10.0,
            Theme::CYAN,
        ) {
            let new_q = gq.round() as u8;
            if new_q != self.state.roblox_settings.graphics_quality
                || self.state.roblox_settings.auto_quality
            {
                self.state.roblox_settings.graphics_quality = new_q;
                self.state.roblox_settings.auto_quality = false;
                if !self.is_sandboxed() {
                    let _ = roblox_config::apply_account_launch_config_selective(
                        &self.installs,
                        &self.state.roblox_settings,
                        &self.state.fps_settings,
                        false,
                        false,
                        true,
                        false,
                        false,
                        false,
                    );
                    if let Some(live) = roblox_config::read_live_game_xml_settings() {
                        self.last_seen_xml_mtime = live.modified_epoch_secs;
                        self.live_game_xml = live;
                    }
                }
                dirty = true;
            }
        }
        y += 52.0;

        let mut vol_bars = (self.state.roblox_settings.master_volume.clamp(0.0, 1.0) * 10.0).round() as u8;
        let vol_lbl = if vol_bars == 0 {
            "Mudo (0/10)".to_string()
        } else {
            format!("{}/10 ({}%)", vol_bars, vol_bars as u32 * 10)
        };
        if volume_bars_control(
            ui,
            fonts,
            Rect::new(left_r.x + 18.0, y, left_r.w - 36.0, 48.0),
            "Volume Principal",
            &vol_lbl,
            &mut vol_bars,
            true,
            Theme::EMERALD,
        ) {
            self.state.roblox_settings.master_volume = (vol_bars as f32) / 10.0;
            if !self.is_sandboxed() {
                let _ = roblox_config::apply_account_launch_config_selective(
                    &self.installs,
                    &self.state.roblox_settings,
                    &self.state.fps_settings,
                    false,
                    false,
                    false,
                    true,
                    false,
                    false,
                );
                if let Some(live) = roblox_config::read_live_game_xml_settings() {
                    self.last_seen_xml_mtime = live.modified_epoch_secs;
                    self.live_game_xml = live;
                }
            }
            dirty = true;
        }
        y += 56.0;

        let mut sens_bars = sensitivity_to_bars(self.state.roblox_settings.mouse_sensitivity);
        let sens_lbl = format!(
            "{}/10 ({:.2}x)",
            sens_bars, self.state.roblox_settings.mouse_sensitivity
        );
        if step_bars_control(
            ui,
            fonts,
            Rect::new(left_r.x + 18.0, y, left_r.w - 36.0, 48.0),
            "Sensibilidade do Mouse",
            &sens_lbl,
            &mut sens_bars,
            1,
            true,
            Theme::INDIGO,
        ) {
            self.state.roblox_settings.mouse_sensitivity = bars_to_sensitivity(sens_bars);
            if !self.is_sandboxed() {
                let _ = roblox_config::apply_account_launch_config_selective(
                    &self.installs,
                    &self.state.roblox_settings,
                    &self.state.fps_settings,
                    false,
                    false,
                    false,
                    false,
                    true,
                    false,
                );
                if let Some(live) = roblox_config::read_live_game_xml_settings() {
                    self.last_seen_xml_mtime = live.modified_epoch_secs;
                    self.live_game_xml = live;
                }
            }
            dirty = true;
        }
        y += 56.0;

        let cam_btn = Rect::new(left_r.x + 18.0, y, left_r.w - 36.0, 34.0);
        let cam_lbl = format!(
            "Modo de Câmera: {}",
            self.state.roblox_settings.camera_mode.label()
        );
        if button(ui, fonts, cam_btn, &cam_lbl, Theme::CYAN, false) {
            self.state.roblox_settings.camera_mode = self.state.roblox_settings.camera_mode.next();
            dirty = true;
        }
        y += 46.0;

        if toggle_switch(
            ui,
            fonts,
            left_r.x + 18.0,
            y,
            left_r.w - 36.0,
            "Abrir em Tela Cheia",
            None,
            &mut self.state.roblox_settings.fullscreen,
            Theme::CYAN,
        ) {
            dirty = true;
        }
        y += 38.0;

        let shift_sub = match self.disk_shift_lock {
            Some(true) => "No arquivo do Roblox: ATIVO (ControlMode = 1)",
            Some(false) => "No arquivo do Roblox: DESATIVADO (0) — salve no Roblox",
            None => "Define ControlMode = 1 em GlobalBasicSettings_13.xml",
        };
        if toggle_switch(
            ui,
            fonts,
            left_r.x + 18.0,
            y,
            left_r.w - 36.0,
            "Ativar Shift Lock (Trava de Mouse)",
            Some(shift_sub),
            &mut self.state.roblox_settings.shift_lock,
            Theme::EMERALD,
        ) {
            dirty = true;
        }
        y += 46.0;

        if toggle_switch(
            ui,
            fonts,
            left_r.x + 18.0,
            y,
            left_r.w - 36.0,
            "Mostrar Estatísticas de Desempenho",
            None,
            &mut self.state.roblox_settings.performance_stats,
            Theme::AMBER,
        ) {
            dirty = true;
        }
        y += 38.0;

        if toggle_switch(
            ui,
            fonts,
            left_r.x + 18.0,
            y,
            left_r.w - 36.0,
            "Dark Mode no Menu Iniciar (Tema Escuro)",
            Some("Sempre inicia o menu do Roblox em modo escuro (appStorage.json)"),
            &mut self.state.roblox_settings.dark_mode,
            Theme::INDIGO,
        ) {
            dirty = true;
            if !self.is_sandboxed() {
                let dark_on = self.state.roblox_settings.dark_mode;
                let all_uids: Vec<u64> = self
                    .state
                    .accounts
                    .iter()
                    .filter(|a| !a.is_demo && a.user_id > 0)
                    .map(|a| a.user_id)
                    .collect();
                let _ = roblox_config::apply_roblox_dark_mode(None, dark_on, &all_uids);
                let cookies: Vec<String> = self
                    .state
                    .accounts
                    .iter()
                    .filter(|a| !a.is_demo && a.cookie_plain.len() >= 20)
                    .map(|a| a.cookie_plain.clone())
                    .collect();
                if !cookies.is_empty() {
                    thread::spawn(move || {
                        for cookie in cookies {
                            let _ = roblox_api::set_user_theme(&cookie, dark_on);
                        }
                    });
                }
            }
        }

        draw_card(right_r, Theme::BG_CARD, Theme::BORDER);
        fonts.text(
            &truncate_for_width(fonts, "Otimizações Gráficas (FastFlags)", right_r.w - 36.0, 16),
            right_r.x + 18.0,
            right_r.y + 26.0,
            16,
            Theme::TEXT_PRIMARY,
            true,
        );
        fonts.text(
            &truncate_for_width(
                fonts,
                "Grava em ClientSettings\\ClientAppSettings.json preservando flags.",
                right_r.w - 36.0,
                12,
            ),
            right_r.x + 18.0,
            right_r.y + 44.0,
            12,
            Theme::TEXT_MUTED,
            false,
        );

        let mut ry = right_r.y + 62.0;
        let ren_btn = Rect::new(right_r.x + 18.0, ry, right_r.w - 36.0, 32.0);
        let ren_lbl = format!(
            "API Gráfica: {}",
            self.state.roblox_settings.renderer.label()
        );
        if button(ui, fonts, ren_btn, &ren_lbl, Theme::INDIGO, false) {
            self.state.roblox_settings.renderer = self.state.roblox_settings.renderer.next();
            dirty = true;
        }
        ry += 40.0;

        // Global Resolution Presets
        let rw_inner = right_r.w - 36.0;
        let res_hdr_lbl = format!(
            "Resolução Geral: {}",
            self.state.roblox_settings.resolution.label()
        );
        let apply_res_w = 108.0;
        fonts.text(
            &truncate_for_width(fonts, &res_hdr_lbl, (rw_inner - apply_res_w - 8.0).max(80.0), 13),
            right_r.x + 18.0,
            ry + 16.0,
            13,
            Theme::EMERALD,
            true,
        );
        let apply_res_r = Rect::new(
            right_r.x + right_r.w - 18.0 - apply_res_w,
            ry,
            apply_res_w,
            24.0,
        );
        let mut apply_res_now = false;
        if button(ui, fonts, apply_res_r, "Aplicar Agora", Theme::EMERALD, false) {
            apply_res_now = true;
        }
        ry += 28.0;

        let g_gap = 6.0;
        let g_w = (rw_inner - g_gap * 3.0) / 4.0;
        for (i, preset) in ResolutionPreset::all().iter().enumerate() {
            let row = i / 4;
            let col = i % 4;
            let pr = Rect::new(
                right_r.x + 18.0 + (col as f32) * (g_w + g_gap),
                ry + (row as f32) * 30.0,
                g_w,
                25.0,
            );
            let active = self.state.roblox_settings.resolution == *preset;
            if button(
                ui,
                fonts,
                pr,
                preset.short_label("Padrão"),
                if active {
                    Theme::EMERALD
                } else {
                    Theme::TEXT_SECONDARY
                },
                active,
            ) {
                self.state.roblox_settings.resolution = *preset;
                if *preset != ResolutionPreset::Default {
                    self.state.roblox_settings.fullscreen = false;
                }
                dirty = true;
                apply_res_now = true;
            }
        }
        ry += 66.0;

        if apply_res_now && !self.is_sandboxed() {
            if let Some((rw, rh)) = self.state.roblox_settings.resolution.dimensions() {
                let mut resized_n = 0usize;
                let mut to_resize: Vec<(u32, isize)> = Vec::new();
                for inst in &self.instances {
                    let has_acc_res = self
                        .running_pids
                        .iter()
                        .find(|(_, p)| **p == inst.pid)
                        .and_then(|(aid, _)| self.state.accounts.iter().find(|a| &a.id == aid))
                        .map(|a| {
                            a.profile.resolution != ResolutionPreset::Default
                                || a.profile.eco_mode
                                || a.profile.compact_window
                        })
                        .unwrap_or(false);
                    if !has_acc_res && inst.hwnd != 0 {
                        to_resize.push((inst.pid, inst.hwnd));
                    }
                }
                for (pid, hwnd) in to_resize {
                    if win_engine::set_window_resolution(hwnd, rw, rh) {
                        self.resized_pids.insert(pid, (rw, rh));
                        resized_n += 1;
                    }
                }
                if resized_n > 0 {
                    self.notify(
                        &format!(
                            "Resolução {}x{} aplicada em {} janela(s) aberta(s).",
                            rw, rh, resized_n
                        ),
                        false,
                    );
                } else {
                    self.notify(
                        &format!(
                            "Resolução geral definida para {}x{} (aplicada ao abrir instâncias).",
                            rw, rh
                        ),
                        false,
                    );
                }
            } else {
                self.notify("Resolução geral restaurada para Padrão (Automático).", false);
            }
        }

        if toggle_switch(
            ui,
            fonts,
            right_r.x + 18.0,
            ry,
            right_r.w - 36.0,
            "Desativar Sombras (Mais FPS)",
            Some("FIntRenderShadowIntensity = 0"),
            &mut self.state.roblox_settings.disable_shadows,
            Theme::EMERALD,
        ) {
            dirty = true;
        }
        ry += 44.0;

        if toggle_switch(
            ui,
            fonts,
            right_r.x + 18.0,
            ry,
            right_r.w - 36.0,
            "Texturas Baixas (Modo Leve / Farm)",
            Some("Reduz uso de VRAM em múltiplas instâncias"),
            &mut self.state.roblox_settings.low_textures,
            Theme::AMBER,
        ) {
            dirty = true;
        }
        ry += 44.0;

        if toggle_switch(
            ui,
            fonts,
            right_r.x + 18.0,
            ry,
            right_r.w - 36.0,
            "Desativar Efeitos Pós-Processamento",
            Some("Remove bloom/blur pesados (FFlagDisablePostFx)"),
            &mut self.state.roblox_settings.disable_post_fx,
            Theme::CYAN,
        ) {
            dirty = true;
        }
        ry += 44.0;

        if toggle_switch(
            ui,
            fonts,
            right_r.x + 18.0,
            ry,
            right_r.w - 36.0,
            "Reduzir Telemetria em Segundo Plano",
            Some("Menos tráfego e CPU ociosa por instância"),
            &mut self.state.roblox_settings.disable_telemetry,
            Theme::INDIGO,
        ) {
            dirty = true;
        }
        ry += 48.0;

        let prev_h = (right_r.y + right_r.h - ry - 14.0).max(84.0);
        let prev_r = Rect::new(right_r.x + 18.0, ry, right_r.w - 36.0, prev_h);
        draw_card(prev_r, Theme::BG_INPUT, Theme::BORDER);
        fonts.text(
            "Prévia ClientAppSettings.json:",
            prev_r.x + 12.0,
            prev_r.y + 18.0,
            12,
            Theme::TEXT_MUTED,
            true,
        );
        let ff_key = format!(
            "{:?}:{}:{}:{}:{}:{}:{}:{}",
            self.state.roblox_settings.renderer,
            self.state.roblox_settings.disable_shadows,
            self.state.roblox_settings.low_textures,
            self.state.roblox_settings.disable_post_fx,
            self.state.roblox_settings.disable_telemetry,
            self.state.fps_settings.enabled,
            self.state.fps_settings.target_fps,
            self.state.fps_settings.unlock_above_240
        );
        if self.fastflags_preview_key != ff_key {
            let preview_val = roblox_config::build_fastflags_map(
                None,
                &self.state.roblox_settings,
                &self.state.fps_settings,
            );
            self.fastflags_preview_json =
                serde_json::to_string_pretty(&preview_val).unwrap_or_default();
            self.fastflags_preview_key = ff_key;
        }
        let mut ly = prev_r.y + 36.0;
        for line in self.fastflags_preview_json.lines() {
            if ly > prev_r.y + prev_r.h - 10.0 {
                break;
            }
            fonts.text(
                &truncate_for_width(fonts, line, prev_r.w - 24.0, 12),
                prev_r.x + 12.0,
                ly,
                12,
                Theme::CYAN,
                false,
            );
            ly += 15.0;
        }

        if dirty {
            self.save_if_interactive();
        }
        (right_r.y + right_r.h) - area.y
    }

    fn draw_profile_toggle_card(
        ui: &mut UiState,
        fonts: &UiFonts,
        x: f32,
        y: f32,
        w: f32,
        title: &str,
        sub_on: &str,
        sub_off: &str,
        value: &mut bool,
        accent: Color,
    ) -> bool {
        let on = *value;
        let box_r = Rect::new(x, y, w, 48.0);
        draw_card(
            box_r,
            if on {
                Theme::mix(Theme::BG_CARD_ALT, accent, 0.14)
            } else {
                Theme::BG_CARD_ALT
            },
            if on {
                Theme::mix(Theme::BORDER, accent, 0.65)
            } else {
                Theme::BORDER
            },
        );
        let sub = if on { sub_on } else { sub_off };
        toggle_switch(
            ui,
            fonts,
            box_r.x + 12.0,
            box_r.y + 3.0,
            box_r.w - 24.0,
            title,
            Some(sub),
            value,
            accent,
        )
    }

    fn save_current_profile_draft(&mut self) {
        let trimmed_name = self.input_new_cfg_profile_name.trim().to_string();
        if trimmed_name.is_empty() {
            self.notify("Digite um nome para o perfil antes de salvar.", true);
            return;
        }
        let existing_idx = self
            .state
            .saved_config_profiles
            .iter()
            .position(|p| p.name.eq_ignore_ascii_case(&trimmed_name));

        let mut prof = self.cfg_profile_draft.clone();
        prof.use_custom = true;
        prof.override_graphics = true;
        prof.override_volume = true;
        prof.override_sensitivity = true;
        prof.override_extras = true;
        if Self::is_afk_profile(Some(&trimmed_name), &prof) {
            prof.mute_audio = true;
            prof.master_volume = 0.0;
        }
        prof.auto_place_id = self.input_new_cfg_profile_place.trim().to_string();
        prof.applied_profile_name = Some(trimmed_name.clone());
        prof.compact_window = matches!(
            prof.resolution,
            ResolutionPreset::Tiny360 | ResolutionPreset::Eco480
        );
        let hud_txt = if prof.perf_overlay {
            "HUD ON"
        } else {
            "HUD OFF"
        };

        if let Some(idx) = existing_idx {
            self.state.saved_config_profiles[idx].name = trimmed_name.clone();
            self.state.saved_config_profiles[idx].custom_fps = self.cfg_profile_draft_fps;
            self.state.saved_config_profiles[idx].anti_afk = self.cfg_profile_draft_anti_afk;
            self.state.saved_config_profiles[idx].profile = prof;
            self.save_if_interactive();
            self.config_subtab = ConfigSubTab::ProfilesList;
            self.tab_scroll = 0.0;
            self.notify(
                &format!("Perfil '{}' atualizado ({})!", trimmed_name, hud_txt),
                false,
            );
        } else {
            let ts = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0);
            let id = format!("prof-{}-{}", self.state.saved_config_profiles.len() + 1, ts);
            self.state.saved_config_profiles.push(SavedConfigProfile {
                id,
                name: trimmed_name.clone(),
                custom_fps: self.cfg_profile_draft_fps,
                anti_afk: self.cfg_profile_draft_anti_afk,
                profile: prof,
            });
            self.save_if_interactive();
            self.config_subtab = ConfigSubTab::ProfilesList;
            self.tab_scroll = 0.0;
            self.notify(
                &format!(
                    "Perfil '{}' criado ({})! Agora você pode aplicá-lo nas contas.",
                    trimmed_name, hud_txt
                ),
                false,
            );
        }
    }

    fn reset_profile_editor_draft(&mut self) {
        self.cfg_profile_draft = AccountProfile::default();
        self.cfg_profile_draft.use_custom = true;
        self.cfg_profile_draft.dark_mode = true;
        self.cfg_profile_draft.override_extras = true;
        self.cfg_profile_draft_fps = Some(60);
        self.cfg_profile_draft_anti_afk = true;
        self.input_new_cfg_profile_name.clear();
        self.input_new_cfg_profile_fps = "60".to_string();
        self.input_new_cfg_profile_place.clear();
    }

    fn draw_profiles_list_subtab(
        &mut self,
        ui: &mut UiState,
        fonts: &UiFonts,
        area: Rect,
    ) -> f32 {
        let compact = area.w < 760.0;
        let n_profs = self.state.saved_config_profiles.len();
        let selected_count = self.state.accounts.iter().filter(|a| a.selected).count();

        // Top Header Bar
        let hdr_h = if compact { 92.0 } else { 62.0 };
        let hdr_r = Rect::new(area.x, area.y, area.w, hdr_h);
        draw_card(hdr_r, Theme::BG_CARD, Theme::BORDER);

        let title_s = format!("Meus Perfis Criados ({})", n_profs);
        let sub_s = if selected_count > 0 {
            format!(
                "{} conta(s) selecionada(s) em Contas & Login — clique em Aplicar para usar em lote.",
                selected_count
            )
        } else {
            "Clique em Editar para personalizar ou aplique um perfil em Contas & Login -> Perfil."
                .to_string()
        };

        if compact {
            fonts.text(&title_s, hdr_r.x + 14.0, hdr_r.y + 24.0, 16, Theme::TEXT_PRIMARY, true);
            if button(
                ui,
                fonts,
                Rect::new(hdr_r.x + 14.0, hdr_r.y + 44.0, hdr_r.w - 28.0, 34.0),
                "+ Novo Perfil",
                Theme::EMERALD,
                true,
            ) {
                self.reset_profile_editor_draft();
                self.config_subtab = ConfigSubTab::ProfileEditor;
                self.tab_scroll = 0.0;
            }
        } else {
            let new_btn_w = 154.0;
            let new_btn_r = Rect::new(hdr_r.x + hdr_r.w - new_btn_w - 16.0, hdr_r.y + 14.0, new_btn_w, 34.0);
            let txt_w = (new_btn_r.x - hdr_r.x - 28.0).max(120.0);
            fonts.text(&title_s, hdr_r.x + 18.0, hdr_r.y + 26.0, 16, Theme::TEXT_PRIMARY, true);
            fonts.text(
                &truncate_for_width(fonts, &sub_s, txt_w, 11),
                hdr_r.x + 18.0,
                hdr_r.y + 45.0,
                11,
                Theme::TEXT_MUTED,
                false,
            );
            if button(ui, fonts, new_btn_r, "+ Novo Perfil", Theme::EMERALD, true) {
                self.reset_profile_editor_draft();
                self.config_subtab = ConfigSubTab::ProfileEditor;
                self.tab_scroll = 0.0;
            }
        }

        let list_y0 = hdr_r.y + hdr_h + 12.0;

        if n_profs == 0 {
            let empty_h = if compact { 276.0 } else { 216.0 };
            let empty_r = Rect::new(area.x, list_y0, area.w, empty_h);
            draw_card(empty_r, Theme::BG_CARD, Theme::BORDER);
            let ex = empty_r.x + 20.0;
            let ew = empty_r.w - 40.0;

            fonts.text(
                "Você ainda não tem nenhum perfil salvo",
                ex,
                empty_r.y + 32.0,
                16,
                Theme::TEXT_PRIMARY,
                true,
            );
            fonts.text(
                &truncate_for_width(
                    fonts,
                    "Crie um perfil do zero ou comece em 1 clique por um dos modelos prontos abaixo:",
                    ew,
                    12,
                ),
                ex,
                empty_r.y + 54.0,
                12,
                Theme::TEXT_SECONDARY,
                false,
            );

            let starters: [(&str, &str, Color); 3] = [
                ("Eco AFK (24 FPS)", "Vulkan • Gráf. 1 • 480x320 • Mudo • AFK ON", Theme::EMERALD),
                ("Farm Leve (30 FPS)", "Vulkan • Gráf. 2 • 640x360 • GPU/CPU Leve", Theme::AMBER),
                ("Qualidade Máx. (144 FPS)", "1080p • Gráf. 10 • HUD ON • Som 8/10", Theme::INDIGO),
            ];
            let sgap = 10.0;
            if compact {
                let mut sy = empty_r.y + 74.0;
                for (i, (t, desc, col)) in starters.iter().enumerate() {
                    let sr = Rect::new(ex, sy, ew, 44.0);
                    draw_card(sr, Theme::BG_CARD_ALT, Theme::mix(Theme::BORDER, *col, 0.4));
                    let bw = 82.0;
                    fonts.text(t, sr.x + 12.0, sr.y + 18.0, 13, *col, true);
                    fonts.text(
                        &truncate_for_width(fonts, desc, sr.w - bw - 28.0, 11),
                        sr.x + 12.0,
                        sr.y + 34.0,
                        11,
                        Theme::TEXT_MUTED,
                        false,
                    );
                    if button(
                        ui,
                        fonts,
                        Rect::new(sr.x + sr.w - bw - 10.0, sr.y + 8.0, bw, 28.0),
                        "Usar",
                        *col,
                        false,
                    ) {
                        self.load_starter_profile_into_editor(i);
                    }
                    sy += 50.0;
                }
            } else {
                let sw = (ew - sgap * 2.0) / 3.0;
                let sy = empty_r.y + 74.0;
                for (i, (t, desc, col)) in starters.iter().enumerate() {
                    let sr = Rect::new(ex + (i as f32) * (sw + sgap), sy, sw, 118.0);
                    draw_card(sr, Theme::BG_CARD_ALT, Theme::mix(Theme::BORDER, *col, 0.45));
                    fonts.text(
                        &truncate_for_width(fonts, t, sr.w - 24.0, 14),
                        sr.x + 12.0,
                        sr.y + 24.0,
                        14,
                        *col,
                        true,
                    );
                    fonts.text(
                        &truncate_for_width(fonts, desc, sr.w - 24.0, 11),
                        sr.x + 12.0,
                        sr.y + 46.0,
                        11,
                        Theme::TEXT_SECONDARY,
                        false,
                    );
                    if button(
                        ui,
                        fonts,
                        Rect::new(sr.x + 12.0, sr.y + 76.0, sr.w - 24.0, 30.0),
                        "Abrir no Editor →",
                        *col,
                        false,
                    ) {
                        self.load_starter_profile_into_editor(i);
                    }
                }
            }

            return (empty_r.y + empty_r.h) - area.y;
        }

        // Rich 2-column gallery of created profiles
        let cols = if compact { 1 } else { 2 };
        let gap = 12.0;
        let card_h = 128.0;
        let col_w = if cols == 2 { (area.w - gap) * 0.5 } else { area.w };

        let mut action_edit: Option<SavedConfigProfile> = None;
        let mut action_duplicate: Option<SavedConfigProfile> = None;
        let mut action_apply_sel: Option<SavedConfigProfile> = None;
        let mut action_delete: Option<usize> = None;

        for (idx, sp) in self.state.saved_config_profiles.iter().enumerate() {
            let row = idx / cols;
            let col = idx % cols;
            let cr = Rect::new(
                area.x + (col as f32) * (col_w + gap),
                list_y0 + (row as f32) * (card_h + gap),
                col_w,
                card_h,
            );
            let used_by: Vec<&str> = self
                .state
                .accounts
                .iter()
                .filter(|a| {
                    a.profile
                        .applied_profile_name
                        .as_deref()
                        .map(|n| n.eq_ignore_ascii_case(&sp.name))
                        .unwrap_or(false)
                })
                .map(|a| a.username.as_str())
                .collect();
            let accent = if sp.profile.eco_mode {
                Theme::EMERALD
            } else if !used_by.is_empty() {
                Theme::INDIGO
            } else {
                Theme::BORDER
            };
            draw_card(
                cr,
                Theme::BG_CARD,
                if !used_by.is_empty() || sp.profile.eco_mode {
                    Theme::mix(Theme::BORDER, accent, 0.55)
                } else {
                    Theme::BORDER
                },
            );

            // Top-right pills: ECO (optional) + HUD ON/OFF + AFK ON/OFF
            let (afk_lbl, afk_bg, afk_fg) = if sp.anti_afk {
                ("AFK ON", Theme::mix(Theme::BG_CARD_ALT, Theme::AMBER, 0.28), Theme::AMBER)
            } else {
                ("AFK OFF", Theme::BG_INPUT, Theme::TEXT_MUTED)
            };
            let (hud_lbl, hud_bg, hud_fg) = if sp.profile.perf_overlay {
                ("HUD ON", Theme::mix(Theme::BG_CARD_ALT, Theme::CYAN, 0.28), Theme::CYAN)
            } else {
                ("HUD OFF", Theme::BG_INPUT, Theme::TEXT_MUTED)
            };
            let w_afk = fonts.measure(afk_lbl, 10, true).width + 14.0;
            let w_hud = fonts.measure(hud_lbl, 10, true).width + 14.0;
            let mut px = cr.x + cr.w - 14.0 - w_afk;
            draw_pill(fonts, px, cr.y + 12.0, afk_lbl, afk_bg, afk_fg, 10);
            px -= w_hud + 5.0;
            draw_pill(fonts, px, cr.y + 12.0, hud_lbl, hud_bg, hud_fg, 10);
            if sp.profile.eco_mode {
                let w_eco = fonts.measure("ECO", 10, true).width + 14.0;
                px -= w_eco + 5.0;
                draw_pill(
                    fonts,
                    px,
                    cr.y + 12.0,
                    "ECO",
                    Theme::mix(Theme::BG_CARD_ALT, Theme::EMERALD, 0.28),
                    Theme::EMERALD,
                    10,
                );
            }

            let name_max_w = (px - cr.x - 22.0).max(80.0);
            fonts.text(
                &truncate_for_width(fonts, &sp.name, name_max_w, 15),
                cr.x + 14.0,
                cr.y + 26.0,
                15,
                Theme::TEXT_PRIMARY,
                true,
            );

            // Line 2: Technical summary
            fonts.text(
                &truncate_for_width(fonts, &sp.summary(), cr.w - 28.0, 11),
                cr.x + 14.0,
                cr.y + 49.0,
                11,
                Theme::TEXT_SECONDARY,
                false,
            );

            // Line 3: Accounts using this profile + Direct Game ID
            let mut meta_parts: Vec<String> = Vec::new();
            if used_by.is_empty() {
                meta_parts.push("Nenhuma conta usando ainda".to_string());
            } else {
                let preview: String = used_by
                    .iter()
                    .take(3)
                    .map(|u| format!("@{}", u))
                    .collect::<Vec<_>>()
                    .join(", ");
                let more = if used_by.len() > 3 {
                    format!(" +{}", used_by.len() - 3)
                } else {
                    String::new()
                };
                meta_parts.push(format!("Em uso ({}): {}{}", used_by.len(), preview, more));
            }
            if !sp.profile.auto_place_id.trim().is_empty() {
                meta_parts.push("Jogo Direto".to_string());
            }
            let meta_line = meta_parts.join("  •  ");
            fonts.text(
                &truncate_for_width(fonts, &meta_line, cr.w - 28.0, 11),
                cr.x + 14.0,
                cr.y + 69.0,
                11,
                if used_by.is_empty() {
                    Theme::TEXT_MUTED
                } else {
                    Theme::CYAN
                },
                !used_by.is_empty(),
            );

            // Bottom row: Editar | Duplicar | Aplicar Sel. | Apagar
            let by = cr.y + 88.0;
            let bgap = 6.0;
            let bw_edit = 74.0;
            let bw_dup = 78.0;
            let bw_del = 70.0;
            let bw_apply = (cr.w - 28.0 - bw_edit - bw_dup - bw_del - bgap * 3.0).max(80.0);

            if button(ui, fonts, Rect::new(cr.x + 14.0, by, bw_edit, 28.0), "Editar", Theme::CYAN, false) {
                action_edit = Some(sp.clone());
            }
            if button(
                ui,
                fonts,
                Rect::new(cr.x + 14.0 + bw_edit + bgap, by, bw_dup, 28.0),
                "Duplicar",
                Theme::TEXT_SECONDARY,
                false,
            ) {
                action_duplicate = Some(sp.clone());
            }
            let apply_lbl = if selected_count > 0 {
                format!("Aplicar ({})", selected_count)
            } else {
                "Aplicar Sel.".to_string()
            };
            if button(
                ui,
                fonts,
                Rect::new(cr.x + 14.0 + bw_edit + bw_dup + bgap * 2.0, by, bw_apply, 28.0),
                &apply_lbl,
                Theme::INDIGO,
                selected_count > 0,
            ) {
                action_apply_sel = Some(sp.clone());
            }
            if button(
                ui,
                fonts,
                Rect::new(cr.x + cr.w - 14.0 - bw_del, by, bw_del, 28.0),
                "Apagar",
                Theme::ROSE,
                false,
            ) {
                action_delete = Some(idx);
            }
        }

        if let Some(sp) = action_edit {
            self.input_new_cfg_profile_name = sp.name.clone();
            self.input_new_cfg_profile_fps = sp
                .custom_fps
                .map(|f| f.to_string())
                .unwrap_or_default();
            self.input_new_cfg_profile_place = sp.profile.auto_place_id.clone();
            self.cfg_profile_draft = sp.profile;
            self.cfg_profile_draft_fps = sp.custom_fps;
            self.cfg_profile_draft_anti_afk = sp.anti_afk;
            self.config_subtab = ConfigSubTab::ProfileEditor;
            self.tab_scroll = 0.0;
            self.notify(&format!("Editando perfil '{}'.", sp.name), false);
        }
        if let Some(sp) = action_duplicate {
            let mut copy_name = format!("{} (Cópia)", sp.name);
            let mut n = 2usize;
            while self
                .state
                .saved_config_profiles
                .iter()
                .any(|p| p.name.eq_ignore_ascii_case(&copy_name))
            {
                copy_name = format!("{} (Cópia {})", sp.name, n);
                n += 1;
            }
            let ts = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0);
            let mut prof = sp.profile.clone();
            prof.applied_profile_name = Some(copy_name.clone());
            self.state.saved_config_profiles.push(SavedConfigProfile {
                id: format!("prof-dup-{}", ts),
                name: copy_name.clone(),
                custom_fps: sp.custom_fps,
                anti_afk: sp.anti_afk,
                profile: prof,
            });
            self.save_if_interactive();
            self.notify(&format!("Perfil duplicado como '{}'.", copy_name), false);
        }
        if let Some(sp) = action_apply_sel {
            let sel_indices: Vec<usize> = self
                .state
                .accounts
                .iter()
                .enumerate()
                .filter(|(_, a)| a.selected)
                .map(|(i, _)| i)
                .collect();
            if sel_indices.is_empty() {
                self.notify(
                    "Selecione 1 ou mais contas em 'Contas & Login' ou use o botão 'Perfil' na conta.",
                    true,
                );
            } else {
                let cnt = sel_indices.len();
                for idx in sel_indices {
                    self.apply_saved_profile_to_account(idx, &sp);
                }
                self.notify(
                    &format!(
                        "Perfil '{}' aplicado em {} conta(s) selecionada(s)!",
                        sp.name, cnt
                    ),
                    false,
                );
            }
        }
        if let Some(idx) = action_delete {
            if idx < self.state.saved_config_profiles.len() {
                let removed = self.state.saved_config_profiles.remove(idx);
                self.save_if_interactive();
                self.notify(&format!("Perfil '{}' apagado.", removed.name), false);
            }
        }

        let total_rows = (n_profs + cols - 1) / cols;
        let grid_h = (total_rows as f32) * card_h + ((total_rows.saturating_sub(1)) as f32) * gap;
        (list_y0 + grid_h) - area.y
    }

    fn load_starter_profile_into_editor(&mut self, starter_idx: usize) {
        match starter_idx {
            0 => {
                self.cfg_profile_draft = AccountProfile::eco_afk();
                self.cfg_profile_draft.override_extras = true;
                self.cfg_profile_draft_fps = Some(24);
                self.cfg_profile_draft_anti_afk = true;
                self.input_new_cfg_profile_name = "Eco AFK".to_string();
                self.input_new_cfg_profile_fps = "24".to_string();
                self.input_new_cfg_profile_place.clear();
            }
            1 => {
                self.cfg_profile_draft = AccountProfile::light_farm();
                self.cfg_profile_draft.override_extras = true;
                self.cfg_profile_draft_fps = Some(30);
                self.cfg_profile_draft_anti_afk = true;
                self.input_new_cfg_profile_name = "Farm Leve".to_string();
                self.input_new_cfg_profile_fps = "30".to_string();
                self.input_new_cfg_profile_place.clear();
            }
            _ => {
                self.cfg_profile_draft = AccountProfile {
                    use_custom: true,
                    override_graphics: true,
                    auto_quality: false,
                    eco_mode: false,
                    graphics_quality: 10,
                    renderer: RendererMode::Auto,
                    low_cpu_mode: false,
                    low_gpu_mode: false,
                    disable_shadows: false,
                    low_textures: false,
                    disable_post_fx: false,
                    disable_telemetry: false,
                    mute_audio: false,
                    override_volume: true,
                    master_volume: 0.8,
                    override_sensitivity: true,
                    mouse_sensitivity: 1.0,
                    compact_window: false,
                    resolution: ResolutionPreset::FullHd1080,
                    camera_mode: CameraMode::Default,
                    fullscreen: false,
                    shift_lock: true,
                    performance_stats: false,
                    override_extras: true,
                    dark_mode: true,
                    perf_overlay: true,
                    auto_place_id: String::new(),
                    applied_profile_name: None,
                };
                self.cfg_profile_draft_fps = Some(144);
                self.cfg_profile_draft_anti_afk = false;
                self.input_new_cfg_profile_name = "Qualidade Máxima".to_string();
                self.input_new_cfg_profile_fps = "144".to_string();
                self.input_new_cfg_profile_place.clear();
            }
        }
        self.config_subtab = ConfigSubTab::ProfileEditor;
        self.tab_scroll = 0.0;
    }

    fn draw_config_profiles_subtab(
        &mut self,
        ui: &mut UiState,
        fonts: &UiFonts,
        area: Rect,
        clip: Option<&str>,
    ) -> f32 {
        let compact = area.w < 780.0;
        let trimmed_name = self.input_new_cfg_profile_name.trim().to_string();
        let is_updating = !trimmed_name.is_empty()
            && self
                .state
                .saved_config_profiles
                .iter()
                .any(|p| p.name.eq_ignore_ascii_case(&trimmed_name));
        let save_lbl = if is_updating {
            "Atualizar Perfil"
        } else {
            "+ Salvar Perfil"
        };

        let mut cur_y = area.y;

        // ── 1. TOP ACTION BAR: Nome do Perfil + Salvar + Modelos Rápidos ──
        let bar_h = if compact { 142.0 } else { 98.0 };
        let bar_r = Rect::new(area.x, cur_y, area.w, bar_h);
        draw_card(bar_r, Theme::BG_CARD, Theme::BORDER);
        let bx = bar_r.x + 16.0;
        let bw = bar_r.w - 32.0;

        if compact {
            text_input(
                ui,
                fonts,
                "new_cfg_profile_name",
                Rect::new(bx, bar_r.y + 12.0, bw, 32.0),
                "Nome do Perfil (Ex.: Farm Leve, PvP 144 FPS, Eco...)",
                &mut self.input_new_cfg_profile_name,
                false,
                clip,
            );
            let sw = (bw - 8.0) * 0.65;
            let cw = bw - 8.0 - sw;
            if button(
                ui,
                fonts,
                Rect::new(bx, bar_r.y + 52.0, sw, 32.0),
                save_lbl,
                Theme::EMERALD,
                true,
            ) {
                self.save_current_profile_draft();
            }
            if button(
                ui,
                fonts,
                Rect::new(bx + sw + 8.0, bar_r.y + 52.0, cw, 32.0),
                "Limpar",
                Theme::TEXT_SECONDARY,
                false,
            ) {
                self.cfg_profile_draft = AccountProfile::default();
                self.cfg_profile_draft.use_custom = true;
                self.cfg_profile_draft.dark_mode = true;
                self.cfg_profile_draft.override_extras = true;
                self.cfg_profile_draft_fps = Some(60);
                self.cfg_profile_draft_anti_afk = true;
                self.input_new_cfg_profile_name.clear();
                self.input_new_cfg_profile_fps = "60".to_string();
                self.input_new_cfg_profile_place.clear();
            }
            let qgap = 6.0;
            let qw = (bw - qgap * 3.0) / 4.0;
            let qy = bar_r.y + 94.0;
            if button(ui, fonts, Rect::new(bx, qy, qw, 28.0), "Global", Theme::CYAN, false) {
                let tmp = SavedConfigProfile::from_global(
                    String::new(),
                    String::new(),
                    &self.state.roblox_settings,
                    &self.state.fps_settings,
                    None,
                );
                self.cfg_profile_draft = tmp.profile;
                self.cfg_profile_draft.perf_overlay = self.state.perf_settings.enabled;
                self.cfg_profile_draft_fps = tmp.custom_fps;
                self.cfg_profile_draft_anti_afk = true;
                self.input_new_cfg_profile_fps = tmp
                    .custom_fps
                    .map(|f| f.to_string())
                    .unwrap_or_default();
                self.notify("Configurações globais carregadas no editor.", false);
            }
            if button(
                ui,
                fonts,
                Rect::new(bx + (qw + qgap), qy, qw, 28.0),
                "Eco AFK",
                Theme::EMERALD,
                false,
            ) {
                self.cfg_profile_draft = AccountProfile::eco_afk();
                self.cfg_profile_draft.override_extras = true;
                self.cfg_profile_draft_fps = Some(24);
                self.cfg_profile_draft_anti_afk = true;
                self.input_new_cfg_profile_fps = "24".to_string();
                self.notify("Modelo Eco AFK carregado (24 FPS • Vulkan • 480x320).", false);
            }
            if button(
                ui,
                fonts,
                Rect::new(bx + (qw + qgap) * 2.0, qy, qw, 28.0),
                "Farm Leve",
                Theme::AMBER,
                false,
            ) {
                self.cfg_profile_draft = AccountProfile::light_farm();
                self.cfg_profile_draft.override_extras = true;
                self.cfg_profile_draft_fps = Some(30);
                self.cfg_profile_draft_anti_afk = true;
                self.input_new_cfg_profile_fps = "30".to_string();
                self.notify("Modelo Farm Leve carregado (30 FPS • Vulkan • Gráf. 2).", false);
            }
            if button(
                ui,
                fonts,
                Rect::new(bx + (qw + qgap) * 3.0, qy, qw, 28.0),
                "Máx.",
                Theme::INDIGO,
                false,
            ) {
                self.cfg_profile_draft = AccountProfile {
                    use_custom: true,
                    override_graphics: true,
                    auto_quality: false,
                    eco_mode: false,
                    graphics_quality: 10,
                    renderer: RendererMode::Auto,
                    low_cpu_mode: false,
                    low_gpu_mode: false,
                    disable_shadows: false,
                    low_textures: false,
                    disable_post_fx: false,
                    disable_telemetry: false,
                    mute_audio: false,
                    override_volume: true,
                    master_volume: 0.8,
                    override_sensitivity: true,
                    mouse_sensitivity: 1.0,
                    compact_window: false,
                    resolution: ResolutionPreset::FullHd1080,
                    camera_mode: CameraMode::Default,
                    fullscreen: false,
                    shift_lock: true,
                    performance_stats: false,
                    override_extras: true,
                    dark_mode: true,
                    perf_overlay: true,
                    auto_place_id: self.input_new_cfg_profile_place.trim().to_string(),
                    applied_profile_name: None,
                };
                self.cfg_profile_draft_fps = Some(144);
                self.cfg_profile_draft_anti_afk = false;
                self.input_new_cfg_profile_fps = "144".to_string();
                self.notify("Modelo Qualidade Máxima carregado (144 FPS • 1080p • HUD ON).", false);
            }
        } else {
            let save_w = 158.0;
            let clear_w = 82.0;
            let lbl_w = 112.0;
            let name_w = (bw - lbl_w - save_w - clear_w - 24.0).max(160.0);
            fonts.text(
                "Nome do Perfil:",
                bx,
                bar_r.y + 33.0,
                13,
                Theme::TEXT_PRIMARY,
                true,
            );
            text_input(
                ui,
                fonts,
                "new_cfg_profile_name",
                Rect::new(bx + lbl_w, bar_r.y + 12.0, name_w, 34.0),
                "Ex.: Farm Leve, PvP 144 FPS, Eco Noturno...",
                &mut self.input_new_cfg_profile_name,
                false,
                clip,
            );
            let clr_r = Rect::new(bx + lbl_w + name_w + 8.0, bar_r.y + 12.0, clear_w, 34.0);
            if button(ui, fonts, clr_r, "Limpar", Theme::TEXT_SECONDARY, false) {
                self.cfg_profile_draft = AccountProfile::default();
                self.cfg_profile_draft.use_custom = true;
                self.cfg_profile_draft.dark_mode = true;
                self.cfg_profile_draft.override_extras = true;
                self.cfg_profile_draft_fps = Some(60);
                self.cfg_profile_draft_anti_afk = true;
                self.input_new_cfg_profile_name.clear();
                self.input_new_cfg_profile_fps = "60".to_string();
                self.input_new_cfg_profile_place.clear();
            }
            let sav_r = Rect::new(clr_r.x + clear_w + 8.0, bar_r.y + 12.0, save_w, 34.0);
            if button(ui, fonts, sav_r, save_lbl, Theme::EMERALD, true) {
                self.save_current_profile_draft();
            }

            // Row 2: Modelos rápidos + live HUD/AFK status pills
            let r2_y = bar_r.y + 56.0;
            fonts.text(
                "Modelos rápidos:",
                bx,
                r2_y + 19.0,
                12,
                Theme::TEXT_MUTED,
                true,
            );
            let mut qx = bx + lbl_w;
            if button(
                ui,
                fonts,
                Rect::new(qx, r2_y, 108.0, 28.0),
                "Puxar Global",
                Theme::CYAN,
                false,
            ) {
                let tmp = SavedConfigProfile::from_global(
                    String::new(),
                    String::new(),
                    &self.state.roblox_settings,
                    &self.state.fps_settings,
                    None,
                );
                self.cfg_profile_draft = tmp.profile;
                self.cfg_profile_draft.perf_overlay = self.state.perf_settings.enabled;
                self.cfg_profile_draft_fps = tmp.custom_fps;
                self.cfg_profile_draft_anti_afk = true;
                self.input_new_cfg_profile_fps = tmp
                    .custom_fps
                    .map(|f| f.to_string())
                    .unwrap_or_default();
                self.notify("Configurações globais carregadas no editor.", false);
            }
            qx += 114.0;
            if button(
                ui,
                fonts,
                Rect::new(qx, r2_y, 88.0, 28.0),
                "Eco AFK",
                Theme::EMERALD,
                false,
            ) {
                self.cfg_profile_draft = AccountProfile::eco_afk();
                self.cfg_profile_draft.override_extras = true;
                self.cfg_profile_draft_fps = Some(24);
                self.cfg_profile_draft_anti_afk = true;
                self.input_new_cfg_profile_fps = "24".to_string();
                self.notify("Modelo Eco AFK carregado (24 FPS • Vulkan • 480x320).", false);
            }
            qx += 94.0;
            if button(
                ui,
                fonts,
                Rect::new(qx, r2_y, 96.0, 28.0),
                "Farm Leve",
                Theme::AMBER,
                false,
            ) {
                self.cfg_profile_draft = AccountProfile::light_farm();
                self.cfg_profile_draft.override_extras = true;
                self.cfg_profile_draft_fps = Some(30);
                self.cfg_profile_draft_anti_afk = true;
                self.input_new_cfg_profile_fps = "30".to_string();
                self.notify("Modelo Farm Leve carregado (30 FPS • Vulkan • Gráf. 2).", false);
            }
            qx += 102.0;
            if button(
                ui,
                fonts,
                Rect::new(qx, r2_y, 118.0, 28.0),
                "Qualidade Máx.",
                Theme::INDIGO,
                false,
            ) {
                self.cfg_profile_draft = AccountProfile {
                    use_custom: true,
                    override_graphics: true,
                    auto_quality: false,
                    eco_mode: false,
                    graphics_quality: 10,
                    renderer: RendererMode::Auto,
                    low_cpu_mode: false,
                    low_gpu_mode: false,
                    disable_shadows: false,
                    low_textures: false,
                    disable_post_fx: false,
                    disable_telemetry: false,
                    mute_audio: false,
                    override_volume: true,
                    master_volume: 0.8,
                    override_sensitivity: true,
                    mouse_sensitivity: 1.0,
                    compact_window: false,
                    resolution: ResolutionPreset::FullHd1080,
                    camera_mode: CameraMode::Default,
                    fullscreen: false,
                    shift_lock: true,
                    performance_stats: false,
                    override_extras: true,
                    dark_mode: true,
                    perf_overlay: true,
                    auto_place_id: self.input_new_cfg_profile_place.trim().to_string(),
                    applied_profile_name: None,
                };
                self.cfg_profile_draft_fps = Some(144);
                self.cfg_profile_draft_anti_afk = false;
                self.input_new_cfg_profile_fps = "144".to_string();
                self.notify("Modelo Qualidade Máxima carregado (144 FPS • 1080p • HUD ON).", false);
            }

            // Right-aligned live pills for HUD & AFK
            let (hud_s, hud_bg, hud_fg) = if self.cfg_profile_draft.perf_overlay {
                ("HUD ON", Theme::mix(Theme::BG_CARD_ALT, Theme::CYAN, 0.28), Theme::CYAN)
            } else {
                ("HUD OFF", Theme::BG_INPUT, Theme::TEXT_MUTED)
            };
            let (afk_s, afk_bg, afk_fg) = if self.cfg_profile_draft_anti_afk {
                ("AFK ON", Theme::mix(Theme::BG_CARD_ALT, Theme::AMBER, 0.28), Theme::AMBER)
            } else {
                ("AFK OFF", Theme::BG_INPUT, Theme::TEXT_MUTED)
            };
            let w_afk = fonts.measure(afk_s, 11, true).width + 18.0;
            let w_hud = fonts.measure(hud_s, 11, true).width + 18.0;
            let pill_x_afk = bar_r.x + bar_r.w - 16.0 - w_afk;
            let pill_x_hud = pill_x_afk - w_hud - 6.0;
            if pill_x_hud > qx + 126.0 {
                draw_pill(fonts, pill_x_hud, r2_y + 4.0, hud_s, hud_bg, hud_fg, 11);
                draw_pill(fonts, pill_x_afk, r2_y + 4.0, afk_s, afk_bg, afk_fg, 11);
            }
        }
        cur_y += bar_h + 12.0;

        // ── 2. BALANCED 2-COLUMN PROFILE EDITOR ──
        let col_h = 804.0;
        let (left_r, right_r) = if compact {
            let lr = Rect::new(area.x, cur_y, area.w, col_h);
            let rr = Rect::new(area.x, lr.y + lr.h + 12.0, area.w, col_h);
            (lr, rr)
        } else {
            let col_w = (area.w - 14.0) * 0.5;
            (
                Rect::new(area.x, cur_y, col_w, col_h),
                Rect::new(area.x + col_w + 14.0, cur_y, col_w, col_h),
            )
        };

        // ── LEFT COLUMN: FPS, Gráficos, Som, Câmera, API, Resolução & Jogo ──
        draw_card(left_r, Theme::BG_CARD, Theme::BORDER);
        let lx = left_r.x + 16.0;
        let lw = left_r.w - 32.0;
        fonts.text(
            "FPS, Gráficos, Som, Câmera & Jogo",
            lx,
            left_r.y + 24.0,
            15,
            Theme::TEXT_PRIMARY,
            true,
        );
        let mut ly = left_r.y + 42.0;

        // Target FPS (10 quick pills in 2 rows + custom typed FPS)
        let fps_hdr = match self.cfg_profile_draft_fps {
            Some(f) => format!("Limitador de FPS do Perfil: {} FPS", f),
            None => "Limitador de FPS do Perfil: Usar Global".to_string(),
        };
        fonts.text(&fps_hdr, lx, ly + 10.0, 12, Theme::CYAN, true);
        let fps_presets: [(Option<u32>, &str); 10] = [
            (None, "Global"),
            (Some(5), "5"),
            (Some(10), "10"),
            (Some(15), "15"),
            (Some(24), "24"),
            (Some(30), "30"),
            (Some(60), "60"),
            (Some(120), "120"),
            (Some(144), "144"),
            (Some(240), "240"),
        ];
        let pill_gap = 5.0;
        let pill_w = (lw - pill_gap * 4.0) / 5.0;
        for (i, (val, lbl)) in fps_presets.iter().enumerate() {
            let row = i / 5;
            let col = i % 5;
            let pr = Rect::new(
                lx + (col as f32) * (pill_w + pill_gap),
                ly + 16.0 + (row as f32) * 31.0,
                pill_w,
                26.0,
            );
            let active = self.cfg_profile_draft_fps == *val;
            if button(
                ui,
                fonts,
                pr,
                lbl,
                if active { Theme::CYAN } else { Theme::TEXT_SECONDARY },
                active,
            ) {
                self.cfg_profile_draft_fps = *val;
                self.input_new_cfg_profile_fps = val.map(|v| v.to_string()).unwrap_or_default();
                if val.map(|v| v > 24).unwrap_or(false) {
                    self.cfg_profile_draft.eco_mode = false;
                }
            }
        }
        let fps_row_y = ly + 79.0;
        let fps_lbl_w = 132.0;
        fonts.text(
            "Digitar FPS (5–999):",
            lx,
            fps_row_y + 19.0,
            12,
            Theme::TEXT_SECONDARY,
            true,
        );
        if text_input(
            ui,
            fonts,
            "new_cfg_profile_fps",
            Rect::new(lx + fps_lbl_w, fps_row_y, lw - fps_lbl_w, 28.0),
            "Ex.: 24, 45, 90, 240 (vazio = Global)",
            &mut self.input_new_cfg_profile_fps,
            false,
            clip,
        ) {
            self.input_new_cfg_profile_fps.retain(|c| c.is_ascii_digit());
            if self.input_new_cfg_profile_fps.len() > 3 {
                self.input_new_cfg_profile_fps.truncate(3);
            }
            let trimmed = self.input_new_cfg_profile_fps.trim();
            if trimmed.is_empty() {
                self.cfg_profile_draft_fps = None;
            } else if let Ok(v) = trimmed.parse::<u32>() {
                let clamped = v.clamp(5, 999);
                self.cfg_profile_draft_fps = Some(clamped);
                if clamped > 24 {
                    self.cfg_profile_draft.eco_mode = false;
                }
            }
        }
        ly += 116.0;

        // Auto Graphics Quality card
        if Self::draw_profile_toggle_card(
            ui,
            fonts,
            lx,
            ly,
            lw,
            "Qualidade Gráfica Automática",
            "ATIVADA: o Roblox ajusta a qualidade automaticamente",
            "DESATIVADA: usa o nível gráfico manual selecionado abaixo",
            &mut self.cfg_profile_draft.auto_quality,
            Theme::CYAN,
        ) {
            if self.cfg_profile_draft.auto_quality {
                self.cfg_profile_draft.eco_mode = false;
            }
        }
        ly += 54.0;

        // Graphics Quality manual slider
        let mut gq = self.cfg_profile_draft.graphics_quality.clamp(1, 10) as f32;
        let gq_val_lbl = if self.cfg_profile_draft.auto_quality {
            "Automático".to_string()
        } else {
            format!("Nível {}", self.cfg_profile_draft.graphics_quality.clamp(1, 10))
        };
        if slider_f32(
            ui,
            fonts,
            Rect::new(lx, ly, lw, 40.0),
            "Nível Gráfico Manual (1 a 10)",
            &gq_val_lbl,
            &mut gq,
            1.0,
            10.0,
            Theme::CYAN,
        ) {
            let new_q = gq.round() as u8;
            if new_q != self.cfg_profile_draft.graphics_quality || self.cfg_profile_draft.auto_quality {
                self.cfg_profile_draft.graphics_quality = new_q;
                self.cfg_profile_draft.auto_quality = false;
                self.cfg_profile_draft.override_graphics = true;
                if new_q > 2 {
                    self.cfg_profile_draft.eco_mode = false;
                }
            }
        }
        ly += 48.0;

        // Volume 10-bar Roblox control
        let mut vol_bars = if self.cfg_profile_draft.mute_audio {
            0
        } else {
            (self.cfg_profile_draft.master_volume.clamp(0.0, 1.0) * 10.0).round() as u8
        };
        let vol_lbl = if vol_bars == 0 {
            "Mudo (0/10)".to_string()
        } else {
            format!("{}/10 ({}%)", vol_bars, vol_bars as u32 * 10)
        };
        if volume_bars_control(
            ui,
            fonts,
            Rect::new(lx, ly, lw, 46.0),
            "Volume do Jogo",
            &vol_lbl,
            &mut vol_bars,
            true,
            Theme::EMERALD,
        ) {
            self.cfg_profile_draft.master_volume = (vol_bars as f32) / 10.0;
            self.cfg_profile_draft.mute_audio = vol_bars == 0;
            self.cfg_profile_draft.override_volume = true;
            if vol_bars > 0 {
                self.cfg_profile_draft.eco_mode = false;
            }
        }
        ly += 54.0;

        // Sensitivity 10-block Roblox control
        let mut sens_bars = sensitivity_to_bars(self.cfg_profile_draft.mouse_sensitivity);
        let sens_lbl = format!(
            "{}/10 ({:.2}x)",
            sens_bars, self.cfg_profile_draft.mouse_sensitivity
        );
        if step_bars_control(
            ui,
            fonts,
            Rect::new(lx, ly, lw, 46.0),
            "Sensibilidade do Mouse",
            &sens_lbl,
            &mut sens_bars,
            1,
            true,
            Theme::INDIGO,
        ) {
            self.cfg_profile_draft.mouse_sensitivity = bars_to_sensitivity(sens_bars);
            self.cfg_profile_draft.override_sensitivity = true;
        }
        ly += 54.0;

        // Camera Mode row
        let cam_hdr = format!("Modo de Câmera: {}", self.cfg_profile_draft.camera_mode.label());
        fonts.text(&cam_hdr, lx, ly + 11.0, 12, Theme::TEXT_SECONDARY, true);
        let cgap = 6.0;
        let cw_btn = (lw - cgap * 3.0) / 4.0;
        for (i, cam) in CameraMode::all().iter().enumerate() {
            let cr = Rect::new(lx + (i as f32) * (cw_btn + cgap), ly + 17.0, cw_btn, 26.0);
            let active = self.cfg_profile_draft.camera_mode == *cam;
            if button(
                ui,
                fonts,
                cr,
                cam.label(),
                if active { Theme::CYAN } else { Theme::TEXT_SECONDARY },
                active,
            ) {
                self.cfg_profile_draft.camera_mode = *cam;
                self.cfg_profile_draft.override_extras = true;
            }
        }
        ly += 50.0;

        // Renderer API row
        let api_hdr = format!("API Gráfica: {}", self.cfg_profile_draft.renderer.label());
        fonts.text(&api_hdr, lx, ly + 11.0, 12, Theme::TEXT_SECONDARY, true);
        let rgap = 6.0;
        let rw_btn = (lw - rgap * 3.0) / 4.0;
        for (i, mode) in RendererMode::all().iter().enumerate() {
            let br = Rect::new(lx + (i as f32) * (rw_btn + rgap), ly + 17.0, rw_btn, 26.0);
            let active = self.cfg_profile_draft.renderer == *mode;
            if button(
                ui,
                fonts,
                br,
                mode.short_label(),
                if active { Theme::INDIGO } else { Theme::TEXT_SECONDARY },
                active,
            ) {
                self.cfg_profile_draft.renderer = *mode;
            }
        }
        ly += 50.0;

        // Resolution presets (2 rows x 4)
        let res_hdr = format!("Resolução: {}", self.cfg_profile_draft.resolution.label());
        fonts.text(&res_hdr, lx, ly + 11.0, 12, Theme::TEXT_SECONDARY, true);
        let res_gap = 6.0;
        let res_w = (lw - res_gap * 3.0) / 4.0;
        for (i, preset) in ResolutionPreset::all().iter().enumerate() {
            let row = i / 4;
            let col = i % 4;
            let pr = Rect::new(
                lx + (col as f32) * (res_w + res_gap),
                ly + 17.0 + (row as f32) * 28.0,
                res_w,
                24.0,
            );
            let active = self.cfg_profile_draft.resolution == *preset;
            if button(
                ui,
                fonts,
                pr,
                preset.short_label("Global"),
                if active { Theme::EMERALD } else { Theme::TEXT_SECONDARY },
                active,
            ) {
                self.cfg_profile_draft.resolution = *preset;
                self.cfg_profile_draft.compact_window = matches!(
                    *preset,
                    ResolutionPreset::Tiny360 | ResolutionPreset::Eco480
                );
                if *preset != ResolutionPreset::Default {
                    self.cfg_profile_draft.fullscreen = false;
                }
            }
        }
        ly += 80.0;

        // Optional Direct Game ID / Link
        fonts.text(
            "ID ou Link do Jogo (Opcional — iniciar direto)",
            lx,
            ly + 11.0,
            12,
            Theme::TEXT_SECONDARY,
            true,
        );
        let clr_g_w = 66.0;
        text_input(
            ui,
            fonts,
            "new_cfg_profile_place",
            Rect::new(lx, ly + 17.0, lw - clr_g_w - 6.0, 28.0),
            "Ex.: 2753915549 ou link (vazio = mantém da conta)",
            &mut self.input_new_cfg_profile_place,
            false,
            clip,
        );
        if button(
            ui,
            fonts,
            Rect::new(lx + lw - clr_g_w, ly + 17.0, clr_g_w, 28.0),
            "Limpar",
            Theme::TEXT_SECONDARY,
            false,
        ) {
            self.input_new_cfg_profile_place.clear();
        }
        ly += 56.0;

        // Live Profile Summary Card
        let sum_r = Rect::new(lx, ly, lw, 128.0);
        draw_card(sum_r, Theme::BG_INPUT, Theme::BORDER);
        fonts.text(
            "Resumo do Perfil em Edição",
            sum_r.x + 12.0,
            sum_r.y + 20.0,
            13,
            Theme::TEXT_PRIMARY,
            true,
        );
        let fps_sum = match self.cfg_profile_draft_fps {
            Some(f) => format!("{} FPS", f),
            None => "Global".to_string(),
        };
        let gfx_sum = if self.cfg_profile_draft.auto_quality {
            "Automático".to_string()
        } else {
            format!("Nível {}", self.cfg_profile_draft.graphics_quality.clamp(1, 10))
        };
        let res_sum = if self.cfg_profile_draft.fullscreen
            && self.cfg_profile_draft.resolution == ResolutionPreset::Default
        {
            "Tela Cheia".to_string()
        } else {
            self.cfg_profile_draft.resolution.label().to_string()
        };
        let line1 = format!(
            "• FPS: {}  |  Gráficos: {}  |  API: {}",
            fps_sum,
            gfx_sum,
            self.cfg_profile_draft.renderer.short_label()
        );
        let line2 = format!(
            "• Janela: {}  |  Câmera: {}",
            res_sum,
            self.cfg_profile_draft.camera_mode.label()
        );
        let line3 = format!(
            "• Som: {}/10  |  Sensib.: {}/10  |  Shift Lock: {}",
            vol_bars,
            sens_bars,
            if self.cfg_profile_draft.shift_lock { "ON" } else { "OFF" }
        );
        let line4 = format!(
            "• Overlay HUD: {}  |  Anti-AFK: {}  |  Eco: {}  |  Dark: {}",
            if self.cfg_profile_draft.perf_overlay { "ON" } else { "OFF" },
            if self.cfg_profile_draft_anti_afk { "ON" } else { "OFF" },
            if self.cfg_profile_draft.eco_mode { "ON" } else { "OFF" },
            if self.cfg_profile_draft.dark_mode { "ON" } else { "OFF" }
        );
        let sw_txt = sum_r.w - 24.0;
        fonts.text(&truncate_for_width(fonts, &line1, sw_txt, 11), sum_r.x + 12.0, sum_r.y + 42.0, 11, Theme::TEXT_SECONDARY, false);
        fonts.text(&truncate_for_width(fonts, &line2, sw_txt, 11), sum_r.x + 12.0, sum_r.y + 62.0, 11, Theme::TEXT_SECONDARY, false);
        fonts.text(&truncate_for_width(fonts, &line3, sw_txt, 11), sum_r.x + 12.0, sum_r.y + 82.0, 11, Theme::TEXT_SECONDARY, false);
        fonts.text(&truncate_for_width(fonts, &line4, sw_txt, 11), sum_r.x + 12.0, sum_r.y + 102.0, 11, Theme::CYAN, true);
        ly += 140.0;

        // Bottom Save button (mirrors top Save button)
        if button(ui, fonts, Rect::new(lx, ly, lw, 38.0), save_lbl, Theme::EMERALD, true) {
            self.save_current_profile_draft();
        }

        // ── RIGHT COLUMN: Todas as 13 Opções em Cartões Estilizados ──
        draw_card(right_r, Theme::BG_CARD, Theme::BORDER);
        let rx = right_r.x + 16.0;
        let rw = right_r.w - 32.0;
        fonts.text(
            "Opções, Overlay HUD, AFK & Otimizações",
            rx,
            right_r.y + 24.0,
            15,
            Theme::TEXT_PRIMARY,
            true,
        );
        let mut ry = right_r.y + 40.0;

        // Section 1: Overlay, Modo Eco, AFK & Janela
        fonts.text(
            "Overlay, Modo Eco, AFK & Janela",
            rx,
            ry + 11.0,
            11,
            Theme::CYAN,
            true,
        );
        draw_line(rx, ry + 17.0, rx + rw, ry + 17.0, 1.0, Theme::BORDER);
        ry += 22.0;

        if Self::draw_profile_toggle_card(
            ui,
            fonts,
            rx,
            ry,
            rw,
            "Modo Económico AFK (Ultra Economia)",
            "ATIVADO: 24 FPS, Vulkan, Gráf. 1, 480x320, mudo e mínimo CPU/GPU",
            "DESATIVADO: usa as configurações manuais escolhidas neste perfil",
            &mut self.cfg_profile_draft.eco_mode,
            Theme::EMERALD,
        ) {
            if self.cfg_profile_draft.eco_mode {
                let keep_hud = self.cfg_profile_draft.perf_overlay;
                let keep_place = self.input_new_cfg_profile_place.trim().to_string();
                self.cfg_profile_draft = AccountProfile::eco_afk();
                self.cfg_profile_draft.perf_overlay = keep_hud;
                self.cfg_profile_draft.auto_place_id = keep_place;
                self.cfg_profile_draft.override_extras = true;
                self.cfg_profile_draft_fps = Some(24);
                self.cfg_profile_draft_anti_afk = true;
                self.input_new_cfg_profile_fps = "24".to_string();
            }
        }
        ry += 54.0;

        Self::draw_profile_toggle_card(
            ui,
            fonts,
            rx,
            ry,
            rw,
            "Ativar Overlay de Desempenho (HUD)",
            "ATIVADA: mostra FPS, GPU, CPU e RAM nas contas com este perfil",
            "DESATIVADA: oculta o HUD de desempenho nas contas com este perfil",
            &mut self.cfg_profile_draft.perf_overlay,
            Theme::CYAN,
        );
        ry += 54.0;

        Self::draw_profile_toggle_card(
            ui,
            fonts,
            rx,
            ry,
            rw,
            "Anti-AFK Ativo nas Contas",
            "ATIVADO: envia pulsos automáticos para não cair por inatividade",
            "DESATIVADO: desliga o Anti-AFK nas contas com este perfil",
            &mut self.cfg_profile_draft_anti_afk,
            Theme::AMBER,
        );
        ry += 54.0;

        Self::draw_profile_toggle_card(
            ui,
            fonts,
            rx,
            ry,
            rw,
            "Dark Mode no Menu Iniciar (Tema Escuro)",
            "ATIVADO: inicia o menu do Roblox sempre em tema escuro",
            "DESATIVADO: mantém o tema padrão do menu do Roblox",
            &mut self.cfg_profile_draft.dark_mode,
            Theme::INDIGO,
        );
        ry += 54.0;

        if Self::draw_profile_toggle_card(
            ui,
            fonts,
            rx,
            ry,
            rw,
            "Abrir em Tela Cheia",
            "ATIVADO: inicia o Roblox em tela cheia (resolução volta p/ Global)",
            "DESATIVADO: inicia em modo janela usando a resolução escolhida",
            &mut self.cfg_profile_draft.fullscreen,
            Theme::CYAN,
        ) {
            self.cfg_profile_draft.override_extras = true;
            if self.cfg_profile_draft.fullscreen {
                self.cfg_profile_draft.resolution = ResolutionPreset::Default;
                self.cfg_profile_draft.compact_window = false;
                self.cfg_profile_draft.eco_mode = false;
            }
        }
        ry += 54.0;

        if Self::draw_profile_toggle_card(
            ui,
            fonts,
            rx,
            ry,
            rw,
            "Ativar Shift Lock (Trava de Mouse)",
            "ATIVADO: libera a trava de câmera com Shift (ControlMode = 1)",
            "DESATIVADO: mantém o Shift Lock desligado no Roblox",
            &mut self.cfg_profile_draft.shift_lock,
            Theme::EMERALD,
        ) {
            self.cfg_profile_draft.override_extras = true;
        }
        ry += 54.0;

        if Self::draw_profile_toggle_card(
            ui,
            fonts,
            rx,
            ry,
            rw,
            "Estatísticas de Desempenho (Roblox)",
            "ATIVADO: exibe a barra nativa de rede/CPU/GPU do próprio Roblox",
            "DESATIVADO: oculta as estatísticas nativas no topo da tela",
            &mut self.cfg_profile_draft.performance_stats,
            Theme::AMBER,
        ) {
            self.cfg_profile_draft.override_extras = true;
        }
        ry += 54.0;

        // Section 2: Otimizações de CPU, GPU & FastFlags
        fonts.text(
            "Otimizações de CPU, GPU & FastFlags",
            rx,
            ry + 14.0,
            11,
            Theme::EMERALD,
            true,
        );
        draw_line(rx, ry + 20.0, rx + rw, ry + 20.0, 1.0, Theme::BORDER);
        ry += 26.0;

        if Self::draw_profile_toggle_card(
            ui,
            fonts,
            rx,
            ry,
            rw,
            "Baixo Uso de CPU (EcoQoS)",
            "ATIVADO: reduz prioridade e consumo de CPU em segundo plano",
            "DESATIVADO: mantém uso normal de CPU para desempenho padrão",
            &mut self.cfg_profile_draft.low_cpu_mode,
            Theme::EMERALD,
        ) {
            if !self.cfg_profile_draft.low_cpu_mode {
                self.cfg_profile_draft.eco_mode = false;
            }
        }
        ry += 54.0;

        if Self::draw_profile_toggle_card(
            ui,
            fonts,
            rx,
            ry,
            rw,
            "Baixo Uso de GPU (Ultra Leve)",
            "ATIVADO: Voxel, sem AA, sem grama e sem DPI alto",
            "DESATIVADO: renderização gráfica normal da placa de vídeo",
            &mut self.cfg_profile_draft.low_gpu_mode,
            Theme::EMERALD,
        ) {
            if self.cfg_profile_draft.low_gpu_mode {
                self.cfg_profile_draft.disable_shadows = true;
                self.cfg_profile_draft.low_textures = true;
                self.cfg_profile_draft.disable_post_fx = true;
            } else {
                self.cfg_profile_draft.eco_mode = false;
            }
        }
        ry += 54.0;

        if Self::draw_profile_toggle_card(
            ui,
            fonts,
            rx,
            ry,
            rw,
            "Desativar Sombras (Mais FPS)",
            "ATIVADO: desliga sombras dinâmicas (FIntRenderShadowIntensity = 0)",
            "DESATIVADO: mantém as sombras padrão do jogo",
            &mut self.cfg_profile_draft.disable_shadows,
            Theme::CYAN,
        ) {
            if !self.cfg_profile_draft.disable_shadows {
                self.cfg_profile_draft.eco_mode = false;
            }
        }
        ry += 54.0;

        if Self::draw_profile_toggle_card(
            ui,
            fonts,
            rx,
            ry,
            rw,
            "Texturas no Mínimo (Modo Batata)",
            "ATIVADO: reduz qualidade das texturas e economiza VRAM/GPU",
            "DESATIVADO: mantém as texturas na resolução normal",
            &mut self.cfg_profile_draft.low_textures,
            Theme::AMBER,
        ) {
            if !self.cfg_profile_draft.low_textures {
                self.cfg_profile_draft.eco_mode = false;
            }
        }
        ry += 54.0;

        if Self::draw_profile_toggle_card(
            ui,
            fonts,
            rx,
            ry,
            rw,
            "Desativar Efeitos Pós-Processamento",
            "ATIVADO: remove bloom, blur e filtros pesados",
            "DESATIVADO: mantém os efeitos visuais de pós-processamento",
            &mut self.cfg_profile_draft.disable_post_fx,
            Theme::CYAN,
        ) {
            if !self.cfg_profile_draft.disable_post_fx {
                self.cfg_profile_draft.eco_mode = false;
            }
        }
        ry += 54.0;

        Self::draw_profile_toggle_card(
            ui,
            fonts,
            rx,
            ry,
            rw,
            "Reduzir Telemetria em Segundo Plano",
            "ATIVADO: menos tráfego de rede e CPU ociosa por instância",
            "DESATIVADO: mantém a telemetria padrão do cliente Roblox",
            &mut self.cfg_profile_draft.disable_telemetry,
            Theme::INDIGO,
        );

        (left_r.y + left_r.h).max(right_r.y + right_r.h) - area.y
    }

    fn draw_anti_afk_tab(&mut self, ui: &mut UiState, fonts: &UiFonts, area: Rect) -> f32 {
        let mut dirty = false;
        let compact = area.w < 720.0;

        let hero_h = if compact { 216.0 } else { 166.0 };
        let hero_r = Rect::new(area.x, area.y, area.w, hero_h);
        draw_card(
            hero_r,
            Theme::BG_CARD,
            if self.state.anti_afk_settings.enabled {
                Theme::mix(Theme::BORDER, Theme::AMBER, 0.55)
            } else {
                Theme::BORDER
            },
        );

        let hero_title_w = if compact {
            hero_r.w - 36.0
        } else {
            (hero_r.w - 390.0).max(180.0)
        };
        fonts.text(
            &truncate_for_width(
                fonts,
                "Proteção Anti-AFK (Impedir Desconexão)",
                hero_title_w,
                18,
            ),
            hero_r.x + 18.0,
            hero_r.y + 28.0,
            18,
            Theme::TEXT_PRIMARY,
            true,
        );
        fonts.text(
            &truncate_for_width(
                fonts,
                "Envia pulsos periódicos automaticamente antes do limite de 20 min do Roblox.",
                hero_title_w,
                12,
            ),
            hero_r.x + 18.0,
            hero_r.y + 48.0,
            12,
            Theme::TEXT_SECONDARY,
            false,
        );

        let active_afk_count = self
            .instances
            .iter()
            .filter(|i| !self.afk_disabled_pids.contains(&i.pid))
            .count();

        let (rem, progress_f64, next_win_lbl) = self.next_afk_countdown();
        let progress = if active_afk_count > 0 {
            progress_f64 as f32
        } else {
            0.0
        };

        let cd_txt = if !self.state.anti_afk_settings.enabled {
            "Anti-AFK Pausado".to_string()
        } else if self.instances.is_empty() {
            "Aguardando janela do Roblox...".to_string()
        } else if active_afk_count == 0 {
            "Nenhuma janela com AFK ON (clique em 'Todas ON')".to_string()
        } else {
            match next_win_lbl {
                Some(ref lbl) => format!(
                    "Próximo pulso em {:02}:{:02} ({})",
                    (rem as u32) / 60,
                    (rem as u32) % 60,
                    lbl
                ),
                None => format!(
                    "Próximo pulso em {:02}:{:02}",
                    (rem as u32) / 60,
                    (rem as u32) % 60
                ),
            }
        };
        let cd_size: u16 = if compact { 19 } else { 23 };
        fonts.text(
            &truncate_for_width(fonts, &cd_txt, hero_r.w - 36.0, cd_size),
            hero_r.x + 18.0,
            if compact { hero_r.y + 84.0 } else { hero_r.y + 92.0 },
            cd_size,
            if self.state.anti_afk_settings.enabled && active_afk_count > 0 {
                Theme::AMBER
            } else {
                Theme::TEXT_MUTED
            },
            true,
        );

        let mode_badge = if self.state.anti_afk_settings.random_interval {
            format!(
                "{}–{}m aleatório",
                self.state.anti_afk_settings.min_interval_minutes,
                self.state.anti_afk_settings.max_interval_minutes
            )
        } else {
            format!("{}m fixo", self.state.anti_afk_settings.interval_minutes)
        };

        fonts.text(
            &truncate_for_width(
                fonts,
                &format!(
                    "Ativas: {}/{}  •  {}  •  Pulsos: {}  •  Último: {}",
                    active_afk_count,
                    self.instances.len(),
                    mode_badge,
                    self.anti_afk_pulses_total,
                    self.anti_afk_last_pulse_label
                ),
                hero_r.w - 36.0,
                13,
            ),
            hero_r.x + 18.0,
            if compact { hero_r.y + 110.0 } else { hero_r.y + 118.0 },
            13,
            Theme::TEXT_SECONDARY,
            false,
        );

        let pb_y = if compact { hero_r.y + 128.0 } else { hero_r.y + 134.0 };
        let pb_r = Rect::new(hero_r.x + 18.0, pb_y, hero_r.w - 36.0, 12.0);
        draw_rounded_rect(pb_r, 6.0, Theme::BG_INPUT);
        draw_rounded_rect(
            Rect::new(pb_r.x, pb_r.y, (pb_r.w * progress).max(10.0), pb_r.h),
            6.0,
            if self.state.anti_afk_settings.enabled {
                Theme::AMBER
            } else {
                Theme::BORDER
            },
        );

        let (tog_btn, pulse_btn) = if compact {
            let bw = (hero_r.w - 46.0) * 0.5;
            let by = hero_r.y + 158.0;
            (
                Rect::new(hero_r.x + 18.0, by, bw, 38.0),
                Rect::new(hero_r.x + 28.0 + bw, by, bw, 38.0),
            )
        } else {
            let pb = Rect::new(hero_r.x + hero_r.w - 196.0, hero_r.y + 22.0, 178.0, 38.0);
            let tb = Rect::new(pb.x - 162.0, hero_r.y + 22.0, 152.0, 38.0);
            (tb, pb)
        };

        if button(ui, fonts, pulse_btn, "Testar Pulso (F8)", Theme::AMBER, true) {
            self.trigger_anti_afk(true);
        }

        if button(
            ui,
            fonts,
            tog_btn,
            if self.state.anti_afk_settings.enabled {
                "Pausar Anti-AFK"
            } else {
                "Ativar Anti-AFK"
            },
            if self.state.anti_afk_settings.enabled {
                Theme::ROSE
            } else {
                Theme::EMERALD
            },
            false,
        ) {
            self.state.anti_afk_settings.enabled = !self.state.anti_afk_settings.enabled;
            if self.state.anti_afk_settings.enabled
                && !self.instances.is_empty()
                && !self.has_active_afk_windows()
            {
                // If user turns Anti-AFK ON while Roblox is open and all windows were OFF, re-enable them!
                self.afk_disabled_pids.clear();
                for inst in &self.instances {
                    if let Some((acc_id, _)) =
                        self.running_pids.iter().find(|(_, p)| **p == inst.pid)
                    {
                        if let Some(acc) =
                            self.state.accounts.iter_mut().find(|a| &a.id == acc_id)
                        {
                            acc.anti_afk = true;
                        }
                    }
                }
            }
            dirty = true;
        }

        let bot_y = hero_r.y + hero_h + 12.0;
        let cfg_needed_h = if self.state.anti_afk_settings.random_interval {
            520.0
        } else {
            474.0
        };
        let win_list_needed_h = (98.0 + self.instances.len() as f32 * 46.0).clamp(168.0, 290.0);
        let (cfg_r, win_r, log_r) = if compact {
            let cr = Rect::new(area.x, bot_y, area.w, cfg_needed_h);
            let wr = Rect::new(area.x, cr.y + cr.h + 12.0, area.w, win_list_needed_h);
            let lr = Rect::new(area.x, wr.y + wr.h + 12.0, area.w, 220.0);
            (cr, wr, lr)
        } else {
            let bot_h = (area.y + area.h - bot_y).max(cfg_needed_h);
            let cfg_w = area.w * 0.46;
            let right_w = area.w - cfg_w - 16.0;
            let wr_h = (bot_h * 0.54).max(200.0);
            let lr_h = (bot_h - wr_h - 12.0).max(160.0);
            (
                Rect::new(area.x, bot_y, cfg_w, bot_h),
                Rect::new(area.x + cfg_w + 16.0, bot_y, right_w, wr_h),
                Rect::new(area.x + cfg_w + 16.0, bot_y + wr_h + 12.0, right_w, lr_h),
            )
        };

        draw_card(cfg_r, Theme::BG_CARD, Theme::BORDER);
        fonts.text(
            &truncate_for_width(fonts, "Configurações do Anti-AFK", cfg_r.w - 36.0, 16),
            cfg_r.x + 18.0,
            cfg_r.y + 26.0,
            16,
            Theme::TEXT_PRIMARY,
            true,
        );

        let mut cy = cfg_r.y + 42.0;
        let mut need_reroll = false;

        if toggle_switch(
            ui,
            fonts,
            cfg_r.x + 18.0,
            cy,
            cfg_r.w - 36.0,
            "Intervalo aleatório (Min–Max)",
            Some("Sorteia o tempo abaixo do limite de 20 min do Roblox"),
            &mut self.state.anti_afk_settings.random_interval,
            Theme::AMBER,
        ) {
            dirty = true;
            need_reroll = true;
        }
        cy += 48.0;

        if self.state.anti_afk_settings.random_interval {
            let mut min_v = self.state.anti_afk_settings.min_interval_minutes as f32;
            if slider_f32(
                ui,
                fonts,
                Rect::new(cfg_r.x + 18.0, cy, cfg_r.w - 36.0, 40.0),
                "Intervalo mínimo (1–18 min)",
                &format!("{} min", self.state.anti_afk_settings.min_interval_minutes),
                &mut min_v,
                1.0,
                18.0,
                Theme::CYAN,
            ) {
                let m = (min_v.round() as u32).clamp(1, 18);
                self.state.anti_afk_settings.min_interval_minutes = m;
                if self.state.anti_afk_settings.max_interval_minutes < m {
                    self.state.anti_afk_settings.max_interval_minutes = m;
                }
                dirty = true;
                need_reroll = true;
            }
            cy += 48.0;

            let mut max_v = self.state.anti_afk_settings.max_interval_minutes as f32;
            if slider_f32(
                ui,
                fonts,
                Rect::new(cfg_r.x + 18.0, cy, cfg_r.w - 36.0, 40.0),
                "Intervalo máximo (limite seguro Roblox)",
                &format!("{} min", self.state.anti_afk_settings.max_interval_minutes),
                &mut max_v,
                1.0,
                18.0,
                Theme::AMBER,
            ) {
                let m = (max_v.round() as u32).clamp(1, 18);
                self.state.anti_afk_settings.max_interval_minutes = m;
                if self.state.anti_afk_settings.min_interval_minutes > m {
                    self.state.anti_afk_settings.min_interval_minutes = m;
                }
                dirty = true;
                need_reroll = true;
            }
            cy += 50.0;
        } else {
            let mut mins = self.state.anti_afk_settings.interval_minutes as f32;
            if slider_f32(
                ui,
                fonts,
                Rect::new(cfg_r.x + 18.0, cy, cfg_r.w - 36.0, 42.0),
                "Intervalo fixo entre pulsos (1–18 min)",
                &format!("{} min", self.state.anti_afk_settings.interval_minutes),
                &mut mins,
                1.0,
                18.0,
                Theme::AMBER,
            ) {
                self.state.anti_afk_settings.interval_minutes = (mins.round() as u32).clamp(1, 18);
                dirty = true;
                need_reroll = true;
            }
            cy += 52.0;
        }

        let meth_r = Rect::new(cfg_r.x + 18.0, cy, cfg_r.w - 36.0, 32.0);
        let meth_lbl = format!("Método: {}", self.state.anti_afk_settings.method.label());
        if button(ui, fonts, meth_r, &meth_lbl, Theme::CYAN, false) {
            self.state.anti_afk_settings.method = self.state.anti_afk_settings.method.next();
            dirty = true;
        }
        cy += 40.0;

        let key_r = Rect::new(cfg_r.x + 18.0, cy, cfg_r.w - 36.0, 32.0);
        let key_lbl = if self.state.anti_afk_settings.vary_action {
            format!(
                "Ação: Aleatória (base: {})",
                self.state.anti_afk_settings.action_key.label()
            )
        } else {
            format!("Ação: {}", self.state.anti_afk_settings.action_key.label())
        };
        if button(ui, fonts, key_r, &key_lbl, Theme::EMERALD, false) {
            self.state.anti_afk_settings.action_key =
                self.state.anti_afk_settings.action_key.next();
            dirty = true;
        }
        cy += 42.0;

        if toggle_switch(
            ui,
            fonts,
            cfg_r.x + 18.0,
            cy,
            cfg_r.w - 36.0,
            "Tempo independente por janela",
            Some("Cada conta pula no seu próprio tempo (não sincronizado)"),
            &mut self.state.anti_afk_settings.per_window_timers,
            Theme::INDIGO,
        ) {
            dirty = true;
            need_reroll = true;
        }
        cy += 46.0;

        if toggle_switch(
            ui,
            fonts,
            cfg_r.x + 18.0,
            cy,
            cfg_r.w - 36.0,
            "Simulação humanizada (anti-robótico)",
            Some("Varia duração da tecla, pausas, ordem e micro-movimentos"),
            &mut self.state.anti_afk_settings.humanize_input,
            Theme::EMERALD,
        ) {
            dirty = true;
        }
        cy += 46.0;

        if toggle_switch(
            ui,
            fonts,
            cfg_r.x + 18.0,
            cy,
            cfg_r.w - 36.0,
            "Variar ação aleatoriamente",
            Some("Alterna entre Pulo, W/S e Câmera a cada ciclo"),
            &mut self.state.anti_afk_settings.vary_action,
            Theme::CYAN,
        ) {
            dirty = true;
        }
        cy += 46.0;

        if toggle_switch(
            ui,
            fonts,
            cfg_r.x + 18.0,
            cy,
            cfg_r.w - 36.0,
            "Detectar janelas automaticamente",
            Some("Reconhece todas as janelas do Roblox abertas"),
            &mut self.state.anti_afk_settings.auto_detect_windows,
            Theme::CYAN,
        ) {
            dirty = true;
            if self.state.anti_afk_settings.auto_detect_windows {
                self.refresh_system();
            }
        }
        cy += 46.0;

        if toggle_switch(
            ui,
            fonts,
            cfg_r.x + 18.0,
            cy,
            cfg_r.w - 36.0,
            "Não interromper se estiver jogando",
            Some("Só pula no Roblox em foco se ficar ocioso (>10s)"),
            &mut self.state.anti_afk_settings.only_background,
            Theme::AMBER,
        ) {
            dirty = true;
        }

        if need_reroll {
            self.reroll_all_afk_timers();
        }

        // Active Roblox Windows Selector Card (toggle Anti-AFK & custom interval per window)
        draw_card(win_r, Theme::BG_CARD, Theme::BORDER);
        let btn_scan_w = if compact { 64.0 } else { 72.0 };
        let btn_all_w = if compact { 64.0 } else { 74.0 };
        let btn_roll_w = if compact { 60.0 } else { 68.0 };
        let win_hdr_w = (win_r.w - btn_scan_w - btn_all_w - btn_roll_w - 48.0).max(80.0);
        fonts.text(
            &truncate_for_width(
                fonts,
                &format!("Janelas Ativas ({}/{})", active_afk_count, self.instances.len()),
                win_hdr_w,
                15,
            ),
            win_r.x + 16.0,
            win_r.y + 26.0,
            15,
            Theme::TEXT_PRIMARY,
            true,
        );

        let scan_now_r = Rect::new(
            win_r.x + win_r.w - btn_scan_w - 12.0,
            win_r.y + 10.0,
            btn_scan_w,
            26.0,
        );
        let all_on_r = Rect::new(scan_now_r.x - btn_all_w - 5.0, win_r.y + 10.0, btn_all_w, 26.0);
        let roll_r = Rect::new(all_on_r.x - btn_roll_w - 5.0, win_r.y + 10.0, btn_roll_w, 26.0);

        if button(ui, fonts, roll_r, "Sortear", Theme::INDIGO, false) {
            self.reroll_all_afk_timers();
            self.notify("Novos tempos aleatórios sorteados para as janelas.", false);
        }
        if button(ui, fonts, all_on_r, "Todas ON", Theme::EMERALD, false) {
            self.afk_disabled_pids.clear();
            self.state.anti_afk_settings.enabled = true;
            for inst in &self.instances {
                self.afk_initialized_pids.insert(inst.pid);
                if let Some((acc_id, _)) =
                    self.running_pids.iter().find(|(_, p)| **p == inst.pid)
                {
                    if let Some(acc) = self.state.accounts.iter_mut().find(|a| &a.id == acc_id) {
                        acc.anti_afk = true;
                    }
                }
            }
            dirty = true;
            self.notify("Anti-AFK ativado para todas as janelas detectadas.", false);
        }
        if button(ui, fonts, scan_now_r, "Detectar", Theme::CYAN, false) {
            self.refresh_system();
            self.notify(
                &format!("{} janela(s) do Roblox detectada(s).", self.instances.len()),
                false,
            );
        }

        draw_line(
            win_r.x + 14.0,
            win_r.y + 42.0,
            win_r.x + win_r.w - 14.0,
            win_r.y + 42.0,
            1.0,
            Theme::BORDER,
        );

        if self.instances.is_empty() {
            self.afk_windows_scroll = 0.0;
            self.afk_windows_scrollbar_dragging = false;
            fonts.text(
                &truncate_for_width(
                    fonts,
                    "Nenhuma janela do Roblox aberta no momento.",
                    win_r.w - 32.0,
                    13,
                ),
                win_r.x + 16.0,
                win_r.y + 68.0,
                13,
                Theme::TEXT_MUTED,
                false,
            );
            fonts.text(
                &truncate_for_width(
                    fonts,
                    "Quando abrir o jogo, cada janela aparecerá aqui com seu tempo individual.",
                    win_r.w - 32.0,
                    12,
                ),
                win_r.x + 16.0,
                win_r.y + 88.0,
                12,
                Theme::TEXT_SECONDARY,
                false,
            );
        } else {
            let list_top = win_r.y + 48.0;
            let list_h = (win_r.y + win_r.h - list_top - 8.0).max(40.0);
            let row_h = 38.0;
            let row_step = 44.0;
            let total_h = (self.instances.len() as f32) * row_step - (row_step - row_h);
            let max_scroll = (total_h - list_h).max(0.0);
            let list_viewport = Rect::new(win_r.x + 2.0, list_top - 2.0, win_r.w - 4.0, list_h + 4.0);

            if max_scroll > 1.0 && ui.hovered(list_viewport) && ui.scroll_delta.abs() > 0.001 {
                self.afk_windows_scroll =
                    (self.afk_windows_scroll - ui.scroll_delta * 46.0).clamp(0.0, max_scroll);
                // Consume wheel scroll so the outer tab doesn't scroll simultaneously
                ui.scroll_delta = 0.0;
            } else {
                self.afk_windows_scroll = self.afk_windows_scroll.min(max_scroll);
            }

            let has_sb = max_scroll > 1.0;
            let sb_pad = if has_sb { 12.0 } else { 0.0 };
            if has_sb {
                let track_r = Rect::new(win_r.x + win_r.w - 11.0, list_top, 6.0, list_h);
                let vis_ratio = (list_h / total_h.max(1.0)).clamp(0.12, 1.0);
                let thumb_h = (track_r.h * vis_ratio).max(24.0).min(track_r.h);
                let hit_r = Rect::new(track_r.x - 5.0, track_r.y, track_r.w + 10.0, track_r.h);
                if !ui.mouse_down {
                    self.afk_windows_scrollbar_dragging = false;
                } else if ui.clicked && ui.hovered(hit_r) {
                    self.afk_windows_scrollbar_dragging = true;
                }
                if self.afk_windows_scrollbar_dragging {
                    let denom = (track_r.h - thumb_h).max(1.0);
                    let frac = ((ui.mouse.y - track_r.y - thumb_h * 0.5) / denom).clamp(0.0, 1.0);
                    self.afk_windows_scroll = frac * max_scroll;
                }
                let s_frac = (self.afk_windows_scroll / max_scroll).clamp(0.0, 1.0);
                let thumb_y = track_r.y + s_frac * (track_r.h - thumb_h);
                let sb_hov = self.afk_windows_scrollbar_dragging || ui.hovered(hit_r);
                draw_rounded_rect(track_r, 3.0, Color::new(0.10, 0.14, 0.22, 0.70));
                let thumb_col = if self.afk_windows_scrollbar_dragging {
                    Theme::AMBER
                } else if sb_hov {
                    Theme::mix(Theme::TEXT_MUTED, Theme::AMBER, 0.60)
                } else {
                    Color::new(0.32, 0.42, 0.58, 0.80)
                };
                draw_rounded_rect(Rect::new(track_r.x, thumb_y, track_r.w, thumb_h), 3.0, thumb_col);
            } else {
                self.afk_windows_scrollbar_dragging = false;
            }

            let clip_r = Rect::new(
                win_r.x + 2.0,
                list_top - 1.0,
                (win_r.w - 4.0 - sb_pad).max(1.0),
                (list_h + 2.0).max(1.0),
            );
            let mut win_ui = ui.clipped_to(clip_r);
            begin_clip(clip_r, ui.scale);

            let mut wy = list_top - self.afk_windows_scroll;
            let mut toggle_pid: Option<u32> = None;
            let mut cycle_preset_pid: Option<u32> = None;
            let mut highlight_target: Option<(u32, isize, String, String)> = None;

            for inst in &self.instances {
                if wy + row_h < list_top - 2.0 {
                    wy += row_step;
                    continue;
                }
                if wy > list_top + list_h + 2.0 {
                    break;
                }
                let ui = &mut win_ui;
                let enabled_for_win = !self.afk_disabled_pids.contains(&inst.pid);
                let is_hl = self.is_window_highlighted(inst.pid);
                let sched_opt = self.afk_window_timers.get(&inst.pid);
                let preset = sched_opt
                    .map(|s| s.preset)
                    .unwrap_or(WindowRangePreset::Global);
                let rem_s = sched_opt.map(|s| s.remaining_secs.max(0.0) as u32);

                let rr = Rect::new(win_r.x + 12.0, wy, (win_r.w - 24.0 - sb_pad).max(120.0), row_h);
                let bd = if is_hl {
                    Theme::EMERALD
                } else if enabled_for_win {
                    Theme::mix(Theme::BORDER, Theme::AMBER, 0.45)
                } else {
                    Theme::BORDER
                };
                draw_card(rr, Theme::BG_CARD_ALT, bd);

                // Checkbox on left
                let cb_r = Rect::new(rr.x + 10.0, rr.y + 9.0, 20.0, 20.0);
                draw_rounded_rect(
                    cb_r,
                    5.0,
                    if enabled_for_win {
                        Theme::AMBER
                    } else {
                        Theme::BG_INPUT
                    },
                );
                if enabled_for_win {
                    draw_line(
                        cb_r.x + 4.5,
                        cb_r.y + 10.5,
                        cb_r.x + 8.5,
                        cb_r.y + 14.5,
                        2.2,
                        Theme::BG_APP,
                    );
                    draw_line(
                        cb_r.x + 8.5,
                        cb_r.y + 14.5,
                        cb_r.x + 15.5,
                        cb_r.y + 6.0,
                        2.2,
                        Theme::BG_APP,
                    );
                }

                let tight_row = rr.w < 340.0;
                let st_w = if tight_row { 50.0 } else { 60.0 };
                let foc_w = if tight_row { 58.0 } else { 68.0 };
                let pre_w = if tight_row { 48.0 } else { 58.0 };
                let st_r = Rect::new(rr.x + rr.w - st_w - 8.0, rr.y + 6.0, st_w, 26.0);
                let foc_r = Rect::new(st_r.x - foc_w - 5.0, rr.y + 6.0, foc_w, 26.0);
                let pre_r = Rect::new(foc_r.x - pre_w - 5.0, rr.y + 6.0, pre_w, 26.0);

                let short_lbl = self.window_short_label(inst);
                let win_lbl = if enabled_for_win && self.state.anti_afk_settings.per_window_timers {
                    if let Some(s) = rem_s {
                        format!("{} • {:02}:{:02}", short_lbl, s / 60, s % 60)
                    } else {
                        short_lbl.clone()
                    }
                } else {
                    short_lbl.clone()
                };
                let max_lbl_w = (pre_r.x - (rr.x + 38.0) - 8.0).max(52.0);
                fonts.text(
                    &truncate_for_width(fonts, &win_lbl, max_lbl_w, 13),
                    rr.x + 38.0,
                    rr.y + 23.0,
                    13,
                    if is_hl {
                        Theme::EMERALD
                    } else if enabled_for_win {
                        Theme::TEXT_PRIMARY
                    } else {
                        Theme::TEXT_MUTED
                    },
                    enabled_for_win || is_hl,
                );

                let pre_col = if preset == WindowRangePreset::Global {
                    Theme::TEXT_SECONDARY
                } else {
                    Theme::INDIGO
                };
                if button(
                    ui,
                    fonts,
                    pre_r,
                    preset.label(),
                    pre_col,
                    preset != WindowRangePreset::Global,
                ) {
                    cycle_preset_pid = Some(inst.pid);
                }
                if button(
                    ui,
                    fonts,
                    foc_r,
                    if is_hl { "Ativa!" } else { "Mostrar" },
                    Theme::EMERALD,
                    true,
                ) {
                    highlight_target = Some((
                        inst.pid,
                        inst.hwnd,
                        short_lbl,
                        self.window_badge_label(inst),
                    ));
                }
                let st_txt = if tight_row {
                    if enabled_for_win { "ON" } else { "OFF" }
                } else if enabled_for_win {
                    "AFK ON"
                } else {
                    "AFK OFF"
                };
                if button(
                    ui,
                    fonts,
                    st_r,
                    st_txt,
                    if enabled_for_win {
                        Theme::AMBER
                    } else {
                        Theme::TEXT_MUTED
                    },
                    enabled_for_win,
                ) || (ui.hovered(cb_r) && ui.clicked)
                {
                    toggle_pid = Some(inst.pid);
                }

                wy += row_step;
            }
            end_clip();

            if let Some((pid, hwnd, short_lbl, badge_lbl)) = highlight_target {
                win_engine::highlight_and_focus_window(hwnd, &badge_lbl);
                self.highlighted_window = Some((pid, Instant::now()));
                self.notify(
                    &format!("Mostrando {} com borda verde.", short_lbl),
                    false,
                );
                self.push_log(
                    "Anti-AFK",
                    &format!("{} destacada em primeiro plano com borda verde.", short_lbl),
                    false,
                );
            }
            if let Some(pid) = cycle_preset_pid {
                let next_preset = self
                    .afk_window_timers
                    .get(&pid)
                    .map(|s| s.preset.next())
                    .unwrap_or(WindowRangePreset::Fast1To3);
                let new_secs = self.roll_interval_secs(next_preset);
                self.afk_window_timers.insert(
                    pid,
                    WindowAfkSchedule {
                        remaining_secs: new_secs,
                        total_secs: new_secs,
                        preset: next_preset,
                    },
                );
                let w_lbl = self.window_short_label_by_pid(pid);
                self.push_log(
                    "Anti-AFK",
                    &format!(
                        "{} definida para intervalo {} (próximo em {:02}:{:02}).",
                        w_lbl,
                        next_preset.label(),
                        (new_secs as u32) / 60,
                        (new_secs as u32) % 60
                    ),
                    false,
                );
            }
            if let Some(pid) = toggle_pid {
                let w_lbl = self.window_short_label_by_pid(pid);
                self.afk_initialized_pids.insert(pid);
                let now_enabled = if self.afk_disabled_pids.contains(&pid) {
                    self.afk_disabled_pids.remove(&pid);
                    self.push_log(
                        "Anti-AFK",
                        &format!("{} reativada no Anti-AFK.", w_lbl),
                        false,
                    );
                    true
                } else {
                    self.afk_disabled_pids.insert(pid);
                    self.push_log(
                        "Anti-AFK",
                        &format!("{} desativada do Anti-AFK.", w_lbl),
                        false,
                    );
                    false
                };
                if let Some((acc_id, _)) = self.running_pids.iter().find(|(_, p)| **p == pid) {
                    if let Some(acc) = self.state.accounts.iter_mut().find(|a| &a.id == acc_id) {
                        acc.anti_afk = now_enabled;
                        dirty = true;
                    }
                }
            }
        }

        draw_card(log_r, Theme::BG_CARD, Theme::BORDER);
        fonts.text(
            &truncate_for_width(fonts, "Registro de Atividades", log_r.w - 36.0, 16),
            log_r.x + 18.0,
            log_r.y + 26.0,
            16,
            Theme::TEXT_PRIMARY,
            true,
        );
        draw_line(
            log_r.x + 14.0,
            log_r.y + 40.0,
            log_r.x + log_r.w - 14.0,
            log_r.y + 40.0,
            1.0,
            Theme::BORDER,
        );

        let mut ly = log_r.y + 62.0;
        for entry in &self.logs {
            if ly > log_r.y + log_r.h - 14.0 {
                break;
            }
            let col = if entry.is_error {
                Theme::ROSE
            } else if entry.category == "Anti-AFK" {
                Theme::AMBER
            } else {
                Theme::TEXT_SECONDARY
            };
            let line = format!("[{}] ({}) {}", entry.timestamp, entry.category, entry.message);
            fonts.text(
                &truncate_for_width(fonts, &line, log_r.w - 32.0, 12),
                log_r.x + 16.0,
                ly,
                12,
                col,
                false,
            );
            ly += 20.0;
        }

        if dirty {
            self.save_if_interactive();
        }
        (cfg_r.y + cfg_r.h).max(log_r.y + log_r.h) - area.y
    }

    fn sync_perf_monitor(&mut self, force_settings: bool) {
        if self.is_sandboxed() {
            return;
        }
        self.perf_overlay_pids
            .retain(|pid| self.instances.iter().any(|i| i.pid == *pid));
        self.perf_overlay_disabled_pids
            .retain(|pid| self.instances.iter().any(|i| i.pid == *pid));

        let any_account_wants_hud = self.state.accounts.iter().any(|a| a.profile.perf_overlay);
        let mut targets = Vec::new();
        if self.state.perf_settings.enabled {
            for inst in &self.instances {
                let matched_acc = self.state.accounts.iter().find(|a| {
                    self.running_pids.get(&a.id).copied() == Some(inst.pid)
                        || inst
                            .linked_account
                            .as_deref()
                            .map(|u| u.eq_ignore_ascii_case(&a.username))
                            .unwrap_or(false)
                });
                let explicitly_off = self.perf_overlay_disabled_pids.contains(&inst.pid);
                let enabled_here = if explicitly_off {
                    false
                } else if let Some(acc) = matched_acc {
                    self.state.perf_settings.overlay_enabled_all
                        || self.perf_overlay_pids.contains(&inst.pid)
                        || acc.profile.perf_overlay
                } else {
                    // Unlinked Roblox window (e.g. opened before RbxMulti or spawned child PID):
                    // show HUD automatically if user enabled Global HUD or has HUD ON on an account!
                    self.state.perf_settings.overlay_enabled_all
                        || self.perf_overlay_pids.contains(&inst.pid)
                        || any_account_wants_hud
                };
                if enabled_here {
                    let fps_hint = matched_acc.and_then(|a| a.custom_fps).or_else(|| {
                        if self.state.fps_settings.enabled {
                            Some(self.state.fps_settings.target_fps)
                        } else {
                            None
                        }
                    });
                    targets.push(perf_monitor::OverlayTarget {
                        pid: inst.pid,
                        hwnd: inst.hwnd,
                        label: self.window_short_label(inst),
                        target_fps_hint: fps_hint,
                    });
                }
            }
        }

        // Always keep live hardware sensors running while viewing the Performance Monitor / Overlay Editor tab,
        // even when in-game HUD overlays ("Monitor: OFF") are toggled off!
        let monitoring_active = self.active_tab == Tab::PerfMonitor
            || (self.state.perf_settings.enabled && !targets.is_empty());
        let tracked_pids: Vec<u32> = self.instances.iter().map(|i| i.pid).collect();

        if !force_settings
            && monitoring_active == self.perf_last_active
            && tracked_pids == self.perf_last_pids
            && targets == self.perf_last_targets
        {
            return;
        }
        self.perf_last_active = monitoring_active;
        self.perf_last_pids = tracked_pids.clone();
        self.perf_last_targets = targets.clone();

        self.perf_engine.update_control(
            monitoring_active,
            tracked_pids,
            targets,
            self.state.perf_settings.clone(),
        );
    }

    fn draw_perf_monitor_tab(
        &mut self,
        ui: &mut UiState,
        fonts: &UiFonts,
        area: Rect,
        clip: Option<&str>,
    ) -> f32 {
        let mut dirty = false;
        let compact = area.w < 760.0;
        let snap = self.perf_engine.snapshot();

        // 1. Top Header Bar + Sub-Tab Switcher (Painel & Contas | Editor de Overlay)
        let hero_h = if compact { 142.0 } else { 70.0 };
        let hero_r = Rect::new(area.x, area.y, area.w, hero_h);
        draw_card(hero_r, Theme::BG_CARD, Theme::BORDER);

        let sub_w = 276.0;
        let right_ctrl_w = if compact {
            0.0
        } else if !snap.is_elevated {
            sub_w + 322.0
        } else {
            sub_w + 148.0
        };
        let title_max_w = (hero_r.w - right_ctrl_w - 36.0).max(150.0);
        fonts.text(
            &truncate_for_width(fonts, "Monitor de Desempenho", title_max_w, 18),
            hero_r.x + 18.0,
            hero_r.y + 28.0,
            18,
            Theme::TEXT_PRIMARY,
            true,
        );
        let hw_sub = format!("{}  •  {}", snap.gpu_name, snap.cpu_name);
        fonts.text(
            &truncate_for_width(fonts, &hw_sub, title_max_w, 12),
            hero_r.x + 18.0,
            hero_r.y + 49.0,
            12,
            Theme::TEXT_SECONDARY,
            false,
        );

        let (sub_dash_btn, sub_edit_btn, master_btn, admin_btn_opt) = if compact {
            let sw = (hero_r.w - 42.0) * 0.5;
            let sd = Rect::new(hero_r.x + 18.0, hero_r.y + 60.0, sw, 30.0);
            let se = Rect::new(hero_r.x + 24.0 + sw, hero_r.y + 60.0, sw, 30.0);
            if !snap.is_elevated {
                let bw = (hero_r.w - 42.0) * 0.5;
                (
                    sd,
                    se,
                    Rect::new(hero_r.x + 18.0, hero_r.y + 98.0, bw, 32.0),
                    Some(Rect::new(hero_r.x + 24.0 + bw, hero_r.y + 98.0, bw, 32.0)),
                )
            } else {
                (
                    sd,
                    se,
                    Rect::new(hero_r.x + 18.0, hero_r.y + 98.0, hero_r.w - 36.0, 32.0),
                    None,
                )
            }
        } else {
            let mb = Rect::new(hero_r.x + hero_r.w - 134.0, hero_r.y + 18.0, 118.0, 34.0);
            let (ab, anchor_x) = if !snap.is_elevated {
                let ab_r = Rect::new(mb.x - 172.0, hero_r.y + 18.0, 164.0, 34.0);
                (Some(ab_r), ab_r.x - 12.0)
            } else {
                (None, mb.x - 12.0)
            };
            let se = Rect::new(anchor_x - 138.0, hero_r.y + 18.0, 138.0, 34.0);
            let sd = Rect::new(se.x - 134.0, hero_r.y + 18.0, 128.0, 34.0);
            (sd, se, mb, ab)
        };

        let is_dash = self.perf_subtab == PerfSubTab::Dashboard;
        let is_edit = self.perf_subtab == PerfSubTab::OverlayEditor;
        if button(
            ui,
            fonts,
            sub_dash_btn,
            "Painel & Contas",
            if is_dash { Theme::CYAN } else { Theme::TEXT_SECONDARY },
            is_dash,
        ) {
            self.perf_subtab = PerfSubTab::Dashboard;
            self.tab_scroll = 0.0;
        }
        if button(
            ui,
            fonts,
            sub_edit_btn,
            "Editor de Overlay",
            if is_edit { Theme::CYAN } else { Theme::TEXT_SECONDARY },
            is_edit,
        ) {
            self.perf_subtab = PerfSubTab::OverlayEditor;
            self.tab_scroll = 0.0;
            if self.editor_selected_id.is_none() {
                self.editor_selected_id = self
                    .state
                    .perf_settings
                    .layout
                    .items
                    .iter()
                    .find(|it| it.kind != OverlayItemKind::Box)
                    .or_else(|| self.state.perf_settings.layout.items.first())
                    .map(|it| it.id.clone());
            }
        }

        if let Some(ab) = admin_btn_opt {
            if button(ui, fonts, ab, "Modo Admin (FPS/°C)", Theme::AMBER, true) {
                match perf_monitor::restart_as_admin() {
                    Ok(()) => {
                        self.save_if_interactive();
                        std::process::exit(0);
                    }
                    Err(e) => self.notify(&e, true),
                }
            }
        }

        let master_lbl = if self.state.perf_settings.enabled {
            "Monitor: ON"
        } else {
            "Monitor: OFF"
        };
        if button(
            ui,
            fonts,
            master_btn,
            master_lbl,
            if self.state.perf_settings.enabled {
                Theme::EMERALD
            } else {
                Theme::ROSE
            },
            self.state.perf_settings.enabled,
        ) {
            self.state.perf_settings.enabled = !self.state.perf_settings.enabled;
            dirty = true;
        }

        if self.perf_subtab == PerfSubTab::OverlayEditor {
            let ed_area = Rect::new(
                area.x,
                hero_r.y + hero_h + 12.0,
                area.w,
                (area.h - hero_h - 12.0).max(400.0),
            );
            let ed_h = self.draw_perf_overlay_editor(ui, fonts, ed_area, &snap, clip);
            if dirty {
                self.save_if_interactive();
                self.sync_perf_monitor(true);
            }
            return (ed_area.y + ed_h) - area.y;
        }

        // 2. Live 4-Card Telemetry Row (FPS, GPU, CPU, RAM)
        let cards_y = hero_r.y + hero_h + 12.0;
        let card_h = 114.0;
        let gap = 12.0;
        let card_rects: [Rect; 4] = if compact {
            let cw = (area.w - gap) * 0.5;
            [
                Rect::new(area.x, cards_y, cw, card_h),
                Rect::new(area.x + cw + gap, cards_y, cw, card_h),
                Rect::new(area.x, cards_y + card_h + gap, cw, card_h),
                Rect::new(area.x + cw + gap, cards_y + card_h + gap, cw, card_h),
            ]
        } else {
            let cw = (area.w - gap * 3.0) / 4.0;
            [
                Rect::new(area.x, cards_y, cw, card_h),
                Rect::new(area.x + (cw + gap), cards_y, cw, card_h),
                Rect::new(area.x + (cw + gap) * 2.0, cards_y, cw, card_h),
                Rect::new(area.x + (cw + gap) * 3.0, cards_y, cw, card_h),
            ]
        };

        // Card 1: FPS
        {
            let r = card_rects[0];
            let on = self.state.perf_settings.show_fps;
            let best_pid_fps = snap
                .per_pid
                .values()
                .filter_map(|p| p.fps.map(|f| (f, p.frametime_ms, p.low1_fps)))
                .max_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
            draw_card(
                r,
                Theme::BG_CARD,
                if on {
                    Theme::mix(Theme::BORDER, Theme::EMERALD, 0.45)
                } else {
                    Theme::BORDER
                },
            );
            fonts.text(
                "FPS (ROBLOX)",
                r.x + 14.0,
                r.y + 22.0,
                11,
                if on { Theme::EMERALD } else { Theme::TEXT_MUTED },
                true,
            );
            let (fps_main, fps_sub, fps_frac) = if let Some((fps, ft, low1)) = best_pid_fps {
                let sub = match (low1, ft) {
                    (Some(l), Some(ms)) => format!("1% Low: {:.0} • {:.1} ms", l, ms),
                    _ => snap.etw_status.clone(),
                };
                (format!("{:.0} FPS", fps), sub, (fps / 144.0).clamp(0.0, 1.0))
            } else if !snap.etw_active && !snap.is_elevated {
                (
                    "—".to_string(),
                    "Use 'Ativar Admin' p/ FPS real".to_string(),
                    0.0,
                )
            } else if self.instances.is_empty() {
                ("—".to_string(), "Abra uma janela do Roblox".to_string(), 0.0)
            } else {
                ("Aguardando".to_string(), snap.etw_status.clone(), 0.0)
            };
            fonts.text(
                &truncate_for_width(fonts, &fps_main, r.w - 28.0, 24),
                r.x + 14.0,
                r.y + 56.0,
                24,
                if on {
                    Theme::TEXT_PRIMARY
                } else {
                    Theme::TEXT_MUTED
                },
                true,
            );
            fonts.text(
                &truncate_for_width(fonts, &fps_sub, r.w - 28.0, 11),
                r.x + 14.0,
                r.y + 78.0,
                11,
                Theme::TEXT_SECONDARY,
                false,
            );
            let bar = Rect::new(r.x + 14.0, r.y + r.h - 18.0, r.w - 28.0, 6.0);
            draw_rounded_rect(bar, 3.0, Theme::BG_INPUT);
            if fps_frac > 0.01 {
                draw_rounded_rect(
                    Rect::new(bar.x, bar.y, (bar.w * fps_frac).max(6.0), bar.h),
                    3.0,
                    Theme::EMERALD,
                );
            }
        }

        // Card 2: GPU (Load % + Temp °C)
        {
            let r = card_rects[1];
            let on = self.state.perf_settings.show_gpu_load || self.state.perf_settings.show_gpu_temp;
            draw_card(
                r,
                Theme::BG_CARD,
                if on {
                    Theme::mix(Theme::BORDER, Theme::CYAN, 0.45)
                } else {
                    Theme::BORDER
                },
            );
            fonts.text(
                "PLACA DE VÍDEO (GPU)",
                r.x + 14.0,
                r.y + 22.0,
                11,
                if on { Theme::CYAN } else { Theme::TEXT_MUTED },
                true,
            );
            let load_s = match snap.gpu_pct {
                Some(v) => format!("{:.0}%", v),
                None => "—".to_string(),
            };
            let temp_s = match snap.gpu_temp_c {
                Some(t) => format!("{:.0}°C", t),
                None => "—".to_string(),
            };
            let main_txt = format!("{}  •  {}", load_s, temp_s);
            fonts.text(
                &truncate_for_width(fonts, &main_txt, r.w - 28.0, 22),
                r.x + 14.0,
                r.y + 56.0,
                22,
                if on {
                    Theme::TEXT_PRIMARY
                } else {
                    Theme::TEXT_MUTED
                },
                true,
            );
            let sub_txt = match (snap.gpu_hotspot_c, snap.gpu_power_w) {
                (Some(hs), Some(pw)) => {
                    format!("{} • Hot {:.0}°C • {:.0}W", snap.gpu_backend, hs, pw)
                }
                (Some(hs), None) => format!("{} • Hotspot {:.0}°C", snap.gpu_backend, hs),
                (None, Some(pw)) => format!("{} • {:.0}W", snap.gpu_backend, pw),
                (None, None) => snap.gpu_backend.clone(),
            };
            fonts.text(
                &truncate_for_width(fonts, &sub_txt, r.w - 28.0, 11),
                r.x + 14.0,
                r.y + 78.0,
                11,
                Theme::TEXT_SECONDARY,
                false,
            );
            let bar = Rect::new(r.x + 14.0, r.y + r.h - 18.0, r.w - 28.0, 6.0);
            draw_rounded_rect(bar, 3.0, Theme::BG_INPUT);
            let frac = (snap.gpu_pct.unwrap_or(0.0) / 100.0).clamp(0.0, 1.0);
            if frac > 0.01 {
                let col = if snap.gpu_temp_c.unwrap_or(0.0) >= 82.0 {
                    Theme::ROSE
                } else {
                    Theme::CYAN
                };
                draw_rounded_rect(
                    Rect::new(bar.x, bar.y, (bar.w * frac).max(6.0), bar.h),
                    3.0,
                    col,
                );
            }
        }

        // Card 3: CPU (Load % + Temp °C)
        {
            let r = card_rects[2];
            let on = self.state.perf_settings.show_cpu_load || self.state.perf_settings.show_cpu_temp;
            draw_card(
                r,
                Theme::BG_CARD,
                if on {
                    Theme::mix(Theme::BORDER, Theme::INDIGO, 0.45)
                } else {
                    Theme::BORDER
                },
            );
            fonts.text(
                "PROCESSADOR (CPU)",
                r.x + 14.0,
                r.y + 22.0,
                11,
                if on { Theme::INDIGO } else { Theme::TEXT_MUTED },
                true,
            );
            let temp_s = perf_monitor::format_temp(snap.cpu_temp_c, snap.is_elevated);
            let main_txt = format!("{:.0}%  •  {}", snap.cpu_pct, temp_s);
            fonts.text(
                &truncate_for_width(fonts, &main_txt, r.w - 28.0, 22),
                r.x + 14.0,
                r.y + 56.0,
                22,
                if on {
                    Theme::TEXT_PRIMARY
                } else {
                    Theme::TEXT_MUTED
                },
                true,
            );
            let sub_txt = match (snap.cpu_clock_avg_mhz, snap.cpu_power_w) {
                (Some(clk), Some(pw)) => {
                    format!("{:.2} GHz • {:.0}W • {}", clk / 1000.0, pw, snap.cpu_temp_source)
                }
                (Some(clk), None) => format!("{:.2} GHz • {}", clk / 1000.0, snap.cpu_temp_source),
                (None, Some(pw)) => format!("{:.0}W • {}", pw, snap.cpu_temp_source),
                (None, None) => format!("Temp: {}", snap.cpu_temp_source),
            };
            fonts.text(
                &truncate_for_width(fonts, &sub_txt, r.w - 28.0, 11),
                r.x + 14.0,
                r.y + 78.0,
                11,
                Theme::TEXT_SECONDARY,
                false,
            );
            let bar = Rect::new(r.x + 14.0, r.y + r.h - 18.0, r.w - 28.0, 6.0);
            draw_rounded_rect(bar, 3.0, Theme::BG_INPUT);
            let frac = (snap.cpu_pct / 100.0).clamp(0.0, 1.0);
            if frac > 0.01 {
                let col = if snap.cpu_temp_c.unwrap_or(0.0) >= 85.0 {
                    Theme::ROSE
                } else {
                    Theme::INDIGO
                };
                draw_rounded_rect(
                    Rect::new(bar.x, bar.y, (bar.w * frac).max(6.0), bar.h),
                    3.0,
                    col,
                );
            }
        }

        // Card 4: RAM (GB + %)
        {
            let r = card_rects[3];
            let on = self.state.perf_settings.show_ram;
            draw_card(
                r,
                Theme::BG_CARD,
                if on {
                    Theme::mix(Theme::BORDER, Theme::AMBER, 0.45)
                } else {
                    Theme::BORDER
                },
            );
            fonts.text(
                "MEMÓRIA RAM",
                r.x + 14.0,
                r.y + 22.0,
                11,
                if on { Theme::AMBER } else { Theme::TEXT_MUTED },
                true,
            );
            let main_txt = if snap.ram_total_gb > 0.1 {
                format!("{:.1}/{:.0} GB", snap.ram_used_gb, snap.ram_total_gb)
            } else {
                "—".to_string()
            };
            fonts.text(
                &truncate_for_width(fonts, &main_txt, r.w - 28.0, 22),
                r.x + 14.0,
                r.y + 56.0,
                22,
                if on {
                    Theme::TEXT_PRIMARY
                } else {
                    Theme::TEXT_MUTED
                },
                true,
            );
            let rbx_ram_mb: f32 = snap.per_pid.values().map(|p| p.ram_mb).sum();
            let sub_txt = if rbx_ram_mb > 1.0 {
                format!(
                    "{:.0}% total • Roblox: {:.1} GB",
                    snap.ram_pct,
                    rbx_ram_mb / 1024.0
                )
            } else {
                format!("{:.0}% em uso no sistema", snap.ram_pct)
            };
            fonts.text(
                &truncate_for_width(fonts, &sub_txt, r.w - 28.0, 11),
                r.x + 14.0,
                r.y + 78.0,
                11,
                Theme::TEXT_SECONDARY,
                false,
            );
            let bar = Rect::new(r.x + 14.0, r.y + r.h - 18.0, r.w - 28.0, 6.0);
            draw_rounded_rect(bar, 3.0, Theme::BG_INPUT);
            let frac = (snap.ram_pct / 100.0).clamp(0.0, 1.0);
            if frac > 0.01 {
                let col = if snap.ram_pct >= 88.0 {
                    Theme::ROSE
                } else {
                    Theme::AMBER
                };
                draw_rounded_rect(
                    Rect::new(bar.x, bar.y, (bar.w * frac).max(6.0), bar.h),
                    3.0,
                    col,
                );
            }
        }

        // 3. Bottom Two-Column Area: Left = Sensors & Overlay Style, Right = Per-Account / Per-Window HUD
        let bot_y = if compact {
            cards_y + card_h * 2.0 + gap + 12.0
        } else {
            cards_y + card_h + 14.0
        };
        let sensors_needed_h = 434.0;
        let accounts_count = self.state.accounts.len();
        let unlinked_count = self
            .instances
            .iter()
            .filter(|inst| {
                !self.state.accounts.iter().any(|a| {
                    self.running_pids.get(&a.id).copied() == Some(inst.pid)
                        || inst
                            .linked_account
                            .as_deref()
                            .map(|u| u.eq_ignore_ascii_case(&a.username))
                            .unwrap_or(false)
                })
            })
            .count();
        let right_needed_h = (118.0 + (accounts_count + unlinked_count) as f32 * 48.0).max(sensors_needed_h);

        let (left_r, right_r) = if compact {
            let lr = Rect::new(area.x, bot_y, area.w, sensors_needed_h);
            let rr = Rect::new(area.x, lr.y + lr.h + 12.0, area.w, right_needed_h);
            (lr, rr)
        } else {
            let bot_h = (area.y + area.h - bot_y).max(sensors_needed_h);
            let lw = area.w * 0.44;
            let rw = area.w - lw - 14.0;
            (
                Rect::new(area.x, bot_y, lw, bot_h),
                Rect::new(area.x + lw + 14.0, bot_y, rw, bot_h.max(right_needed_h)),
            )
        };

        // LEFT CARD: Selectable Sensors + Overlay Style
        draw_card(left_r, Theme::BG_CARD, Theme::BORDER);
        let lx = left_r.x + 16.0;
        let lw = left_r.w - 32.0;
        let mut ly = left_r.y + 26.0;

        fonts.text(
            &truncate_for_width(fonts, "Sensores & Estilo do HUD", lw, 16),
            lx,
            ly,
            16,
            Theme::TEXT_PRIMARY,
            true,
        );
        ly += 16.0;

        if toggle_switch(
            ui,
            fonts,
            lx,
            ly,
            lw,
            "HUD em todas as janelas abertas",
            Some("Mostra o painel flutuante mesmo sem marcar a conta"),
            &mut self.state.perf_settings.overlay_enabled_all,
            Theme::CYAN,
        ) {
            dirty = true;
        }
        ly += 50.0;

        draw_line(lx, ly - 4.0, lx + lw, ly - 4.0, 1.0, Theme::BORDER);
        fonts.text(
            "ESCOLHA OS SENSORES ATIVOS:",
            lx,
            ly + 14.0,
            11,
            Theme::TEXT_MUTED,
            true,
        );
        ly += 24.0;

        if toggle_switch(
            ui,
            fonts,
            lx,
            ly,
            lw,
            "FPS (Quadros por segundo)",
            None,
            &mut self.state.perf_settings.show_fps,
            Theme::EMERALD,
        ) {
            dirty = true;
        }
        ly += 34.0;

        if toggle_switch(
            ui,
            fonts,
            lx,
            ly,
            lw,
            "Uso de Placa de Vídeo (GPU %)",
            None,
            &mut self.state.perf_settings.show_gpu_load,
            Theme::CYAN,
        ) {
            dirty = true;
        }
        ly += 34.0;

        if toggle_switch(
            ui,
            fonts,
            lx,
            ly,
            lw,
            "Temperatura da Placa de Vídeo (°C)",
            None,
            &mut self.state.perf_settings.show_gpu_temp,
            Theme::CYAN,
        ) {
            dirty = true;
        }
        ly += 34.0;

        if toggle_switch(
            ui,
            fonts,
            lx,
            ly,
            lw,
            "Uso de Processador (CPU %)",
            None,
            &mut self.state.perf_settings.show_cpu_load,
            Theme::INDIGO,
        ) {
            dirty = true;
        }
        ly += 34.0;

        if toggle_switch(
            ui,
            fonts,
            lx,
            ly,
            lw,
            "Temperatura do Processador (°C)",
            None,
            &mut self.state.perf_settings.show_cpu_temp,
            Theme::INDIGO,
        ) {
            dirty = true;
        }
        ly += 34.0;

        if toggle_switch(
            ui,
            fonts,
            lx,
            ly,
            lw,
            "Uso de Memória RAM",
            None,
            &mut self.state.perf_settings.show_ram,
            Theme::AMBER,
        ) {
            dirty = true;
        }
        ly += 42.0;

        draw_line(lx, ly - 6.0, lx + lw, ly - 6.0, 1.0, Theme::BORDER);
        let third_w = (lw - 12.0) / 3.0;
        let corner_btn = Rect::new(lx, ly + 4.0, third_w, 30.0);
        let corner_lbl = format!("Canto: {}", self.state.perf_settings.corner.label());
        if button(ui, fonts, corner_btn, &corner_lbl, Theme::CYAN, false) {
            self.state.perf_settings.corner = self.state.perf_settings.corner.next();
            let (hx, hy) = match self.state.perf_settings.corner {
                OverlayCorner::TopLeft => (-1, -1),
                OverlayCorner::TopRight => (1, -1),
                OverlayCorner::BottomLeft => (-1, 1),
                OverlayCorner::BottomRight => (1, 1),
            };
            self.state.perf_settings.layout.align_to(hx, hy);
            dirty = true;
        }
        let all_sens_btn = Rect::new(lx + third_w + 6.0, ly + 4.0, third_w, 30.0);
        if button(ui, fonts, all_sens_btn, "Sensores (31+)", Theme::EMERALD, false) {
            self.sensor_picker_open = true;
            self.sensor_picker_for_editor = false;
            self.sensor_picker_scroll = 0.0;
            self.sensor_picker_group_idx = 0;
            self.sensor_picker_query.clear();
        }
        let open_ed_btn = Rect::new(lx + (third_w + 6.0) * 2.0, ly + 4.0, third_w, 30.0);
        if button(ui, fonts, open_ed_btn, "Editor Visual →", Theme::INDIGO, true) {
            self.perf_subtab = PerfSubTab::OverlayEditor;
            self.tab_scroll = 0.0;
        }
        ly += 42.0;

        let mut op_pct = ((self.state.perf_settings.opacity as f32) / 255.0 * 100.0).clamp(45.0, 100.0);
        if slider_f32(
            ui,
            fonts,
            Rect::new(lx, ly, lw, 40.0),
            "Opacidade do painel flutuante",
            &format!("{:.0}%", op_pct),
            &mut op_pct,
            45.0,
            100.0,
            Theme::CYAN,
        ) {
            self.state.perf_settings.opacity = ((op_pct / 100.0) * 255.0).round().clamp(115.0, 255.0) as u8;
            dirty = true;
        }

        // RIGHT CARD: Individual Per-Account & Per-Window Monitor Control
        draw_card(right_r, Theme::BG_CARD, Theme::BORDER);
        let rx = right_r.x + 16.0;
        let rw = right_r.w - 32.0;

        let btn_off_w = 72.0;
        let btn_on_w = 72.0;
        let hdr_w = (rw - btn_off_w - btn_on_w - 14.0).max(100.0);
        fonts.text(
            &truncate_for_width(fonts, "Monitor Individual por Conta / Janela", hdr_w, 15),
            rx,
            right_r.y + 26.0,
            15,
            Theme::TEXT_PRIMARY,
            true,
        );
        let all_off_r = Rect::new(rx + rw - btn_off_w, right_r.y + 10.0, btn_off_w, 26.0);
        let all_on_r = Rect::new(all_off_r.x - btn_on_w - 6.0, right_r.y + 10.0, btn_on_w, 26.0);
        if button(ui, fonts, all_on_r, "Todas ON", Theme::EMERALD, false) {
            self.state.perf_settings.enabled = true;
            self.perf_overlay_disabled_pids.clear();
            for acc in &mut self.state.accounts {
                acc.profile.perf_overlay = true;
            }
            for inst in &self.instances {
                self.perf_overlay_pids.insert(inst.pid);
            }
            dirty = true;
            self.notify("HUD de desempenho ativado para todas as contas.", false);
        }
        if button(ui, fonts, all_off_r, "Todas OFF", Theme::ROSE, false) {
            for acc in &mut self.state.accounts {
                acc.profile.perf_overlay = false;
            }
            self.perf_overlay_pids.clear();
            self.perf_overlay_disabled_pids.clear();
            self.state.perf_settings.overlay_enabled_all = false;
            dirty = true;
            self.notify("HUD de desempenho desativado em todas as contas.", false);
        }

        draw_line(
            rx,
            right_r.y + 42.0,
            rx + rw,
            right_r.y + 42.0,
            1.0,
            Theme::BORDER,
        );

        let mut ry = right_r.y + 52.0;
        let mut toggle_acc_idx: Option<usize> = None;
        let mut toggle_unlinked_pid: Option<u32> = None;

        for (idx, acc) in self.state.accounts.iter().enumerate() {
            let row_r = Rect::new(rx, ry, rw, 42.0);
            let matched_inst = self.instances.iter().find(|inst| {
                self.running_pids.get(&acc.id).copied() == Some(inst.pid)
                    || inst
                        .linked_account
                        .as_deref()
                        .map(|u| u.eq_ignore_ascii_case(&acc.username))
                        .unwrap_or(false)
            });
            let hud_on = acc.profile.perf_overlay || self.state.perf_settings.overlay_enabled_all;
            let bd = if hud_on {
                Theme::mix(Theme::BORDER, Theme::CYAN, 0.55)
            } else {
                Theme::BORDER
            };
            draw_card(row_r, Theme::BG_CARD_ALT, bd);

            let tog_w = 78.0;
            let tog_r = Rect::new(row_r.x + row_r.w - tog_w - 8.0, row_r.y + 8.0, tog_w, 26.0);
            let txt_w = (tog_r.x - (row_r.x + 12.0) - 8.0).max(80.0);

            let title = if matched_inst.is_some() {
                format!("@{}  (Em Jogo)", acc.username)
            } else {
                format!("@{}", acc.username)
            };
            fonts.text(
                &truncate_for_width(fonts, &title, txt_w, 13),
                row_r.x + 12.0,
                row_r.y + 17.0,
                13,
                if matched_inst.is_some() {
                    Theme::TEXT_PRIMARY
                } else {
                    Theme::TEXT_SECONDARY
                },
                true,
            );

            let metrics_line = if let Some(inst) = matched_inst {
                if let Some(p) = snap.per_pid.get(&inst.pid) {
                    let fps_s = match p.fps {
                        Some(f) => format!("{:.0} FPS", f),
                        None => "FPS —".to_string(),
                    };
                    format!(
                        "{} • CPU {:.0}% • GPU {:.0}% • {:.0} MB",
                        fps_s, p.cpu_pct, p.gpu_pct, p.ram_mb
                    )
                } else {
                    format!("PID {} • Lendo sensores...", inst.pid)
                }
            } else if acc.profile.perf_overlay {
                "HUD será aberto automaticamente ao iniciar esta conta".to_string()
            } else {
                "Offline — clique em HUD ON para monitorar ao abrir".to_string()
            };
            fonts.text(
                &truncate_for_width(fonts, &metrics_line, txt_w, 11),
                row_r.x + 12.0,
                row_r.y + 34.0,
                11,
                if matched_inst.is_some() {
                    Theme::CYAN
                } else {
                    Theme::TEXT_MUTED
                },
                false,
            );

            let lbl = if acc.profile.perf_overlay {
                "HUD ON"
            } else if self.state.perf_settings.overlay_enabled_all {
                "Global"
            } else {
                "HUD OFF"
            };
            if button(
                ui,
                fonts,
                tog_r,
                lbl,
                if acc.profile.perf_overlay {
                    Theme::CYAN
                } else if self.state.perf_settings.overlay_enabled_all {
                    Theme::EMERALD
                } else {
                    Theme::TEXT_MUTED
                },
                acc.profile.perf_overlay,
            ) {
                toggle_acc_idx = Some(idx);
            }

            ry += 48.0;
        }

        // Also show any detected Roblox windows not linked to a saved account
        let any_acc_hud = self.state.accounts.iter().any(|a| a.profile.perf_overlay);
        for inst in &self.instances {
            let already_listed = self.state.accounts.iter().any(|a| {
                self.running_pids.get(&a.id).copied() == Some(inst.pid)
                    || inst
                        .linked_account
                        .as_deref()
                        .map(|u| u.eq_ignore_ascii_case(&a.username))
                        .unwrap_or(false)
            });
            if already_listed {
                continue;
            }
            let row_r = Rect::new(rx, ry, rw, 42.0);
            let explicitly_off = self.perf_overlay_disabled_pids.contains(&inst.pid);
            let on_pid = !explicitly_off
                && (self.perf_overlay_pids.contains(&inst.pid)
                    || self.state.perf_settings.overlay_enabled_all
                    || any_acc_hud);
            let hud_on = on_pid;
            draw_card(
                row_r,
                Theme::BG_CARD_ALT,
                if hud_on {
                    Theme::mix(Theme::BORDER, Theme::EMERALD, 0.5)
                } else {
                    Theme::BORDER
                },
            );
            let tog_w = 78.0;
            let tog_r = Rect::new(row_r.x + row_r.w - tog_w - 8.0, row_r.y + 8.0, tog_w, 26.0);
            let txt_w = (tog_r.x - (row_r.x + 12.0) - 8.0).max(80.0);

            let wlbl = format!("{} (PID {})", self.window_short_label(inst), inst.pid);
            fonts.text(
                &truncate_for_width(fonts, &wlbl, txt_w, 13),
                row_r.x + 12.0,
                row_r.y + 17.0,
                13,
                Theme::TEXT_PRIMARY,
                true,
            );
            let metrics_line = if let Some(p) = snap.per_pid.get(&inst.pid) {
                let fps_s = match p.fps {
                    Some(f) => format!("{:.0} FPS", f),
                    None => "FPS —".to_string(),
                };
                format!(
                    "{} • CPU {:.0}% • GPU {:.0}% • {:.0} MB",
                    fps_s, p.cpu_pct, p.gpu_pct, p.ram_mb
                )
            } else {
                "Janela aberta • Lendo métricas...".to_string()
            };
            fonts.text(
                &truncate_for_width(fonts, &metrics_line, txt_w, 11),
                row_r.x + 12.0,
                row_r.y + 34.0,
                11,
                Theme::CYAN,
                false,
            );

            if button(
                ui,
                fonts,
                tog_r,
                if on_pid { "HUD ON" } else { "HUD OFF" },
                if on_pid {
                    Theme::EMERALD
                } else {
                    Theme::TEXT_MUTED
                },
                on_pid,
            ) {
                toggle_unlinked_pid = Some(inst.pid);
            }
            ry += 48.0;
        }

        if let Some(idx) = toggle_acc_idx {
            if let Some(acc) = self.state.accounts.get_mut(idx) {
                acc.profile.perf_overlay = !acc.profile.perf_overlay;
                if acc.profile.perf_overlay {
                    self.state.perf_settings.enabled = true;
                    if let Some(&pid) = self.running_pids.get(&acc.id) {
                        self.perf_overlay_disabled_pids.remove(&pid);
                    }
                }
                dirty = true;
            }
        }
        if let Some(pid) = toggle_unlinked_pid {
            let currently_on = !self.perf_overlay_disabled_pids.contains(&pid)
                && (self.perf_overlay_pids.contains(&pid)
                    || self.state.perf_settings.overlay_enabled_all
                    || self.state.accounts.iter().any(|a| a.profile.perf_overlay));
            if currently_on {
                self.perf_overlay_pids.remove(&pid);
                self.perf_overlay_disabled_pids.insert(pid);
            } else {
                self.perf_overlay_disabled_pids.remove(&pid);
                self.perf_overlay_pids.insert(pid);
                self.state.perf_settings.enabled = true;
            }
            dirty = true;
        }

        let note_y = (ry + 8.0).max(right_r.y + right_r.h - 28.0);
        if note_y + 12.0 <= right_r.y + right_r.h {
            fonts.text(
                &truncate_for_width(
                    fonts,
                    "100% seguro (sem injeção no Roblox): painel flutuante externo que não rouba cliques.",
                    rw,
                    11,
                ),
                rx,
                note_y,
                11,
                Theme::TEXT_MUTED,
                false,
            );
        }

        if dirty {
            self.state.perf_settings.save_active_profile();
            self.save_if_interactive();
            self.sync_perf_monitor(true);
        }

        (left_r.y + left_r.h).max(right_r.y + right_r.h) - area.y
    }

    fn draw_perf_overlay_editor(
        &mut self,
        ui: &mut UiState,
        fonts: &UiFonts,
        area: Rect,
        snap: &perf_monitor::PerfSnapshot,
        clip: Option<&str>,
    ) -> f32 {
        const PALETTE: [[u8; 3]; 12] = [
            [241, 245, 249], // white
            [148, 163, 184], // slate
            [56, 189, 248],  // cyan
            [34, 211, 238],  // aqua
            [16, 185, 129],  // emerald
            [34, 197, 94],   // green
            [250, 204, 21],  // yellow
            [245, 158, 11],  // amber
            [249, 115, 22],  // orange
            [244, 63, 94],   // rose
            [129, 140, 248], // indigo
            [192, 132, 252], // purple
        ];
        const BG_PALETTE: [[u8; 3]; 6] = [
            [11, 16, 27],
            [15, 23, 42],
            [22, 32, 51],
            [0, 0, 0],
            [28, 25, 23],
            [30, 27, 75],
        ];

        self.state.perf_settings.ensure_profiles_seeded();
        let mut dirty = false;
        let mut live_sync_only = false;
        let mut toast_msg: Option<(String, bool)> = None;
        let stacked = area.w < 840.0;

        // 1. Top Studio Toolbar: Saved Profiles (Standard + Custom) • Clone • New • Save • Scale • Opacity
        let tb_h = if stacked { 136.0 } else { 94.0 };
        let tb_r = Rect::new(area.x, area.y, area.w, tb_h);
        draw_card(tb_r, Theme::BG_CARD, Theme::BORDER);

        // Row 1: Profile Picker (< Name >) + Rename + Salvar + Clonar + +Novo + Apagar/Reset
        let row1_y = tb_r.y + 10.0;
        let p_names: Vec<(String, bool)> = self
            .state
            .perf_settings
            .saved_profiles
            .iter()
            .map(|p| (p.preset_name.clone(), p.is_builtin))
            .collect();
        let cur_p_idx = p_names
            .iter()
            .position(|(n, _)| *n == self.state.perf_settings.active_profile)
            .unwrap_or(0);
        let cur_is_builtin = p_names.get(cur_p_idx).map(|(_, b)| *b).unwrap_or(true);

        if self.editor_profile_name != self.state.perf_settings.active_profile
            && ui.active_input.as_deref() != Some("ov_profile_name")
        {
            self.editor_profile_name = self.state.perf_settings.active_profile.clone();
        }

        let mut x_cur = tb_r.x + 14.0;
        fonts.text("PERFIL:", x_cur, row1_y + 19.0, 11, Theme::TEXT_MUTED, true);
        x_cur += 50.0;

        // Segmented Profile Switcher (< Name >)
        let sel_w = if stacked { 140.0 } else { 188.0 };
        draw_rounded_rect(Rect::new(x_cur, row1_y, sel_w, 28.0), 7.0, Theme::BG_INPUT);
        if soft_button(ui, fonts, Rect::new(x_cur + 2.0, row1_y + 2.0, 24.0, 24.0), "<", Theme::CYAN, false)
            && !p_names.is_empty()
        {
            if self.editor_unsaved {
                self.state.perf_settings.save_active_profile();
            }
            let prev_i = (cur_p_idx + p_names.len() - 1) % p_names.len();
            let target_name = p_names[prev_i].0.clone();
            self.state.perf_settings.select_profile(&target_name);
            self.editor_profile_name = target_name;
            self.editor_selected_id = self
                .state
                .perf_settings
                .layout
                .items
                .iter()
                .find(|it| it.kind != OverlayItemKind::Box)
                .map(|it| it.id.clone());
            self.editor_unsaved = false;
            dirty = true;
        }
        let tag_lbl = if cur_is_builtin {
            format!("{} (Padrão)", self.state.perf_settings.active_profile)
        } else {
            self.state.perf_settings.active_profile.clone()
        };
        let mid_w = sel_w - 56.0;
        let shown_p = truncate_for_width(fonts, &tag_lbl, mid_w, 12);
        let pm = fonts.measure(&shown_p, 12, true);
        fonts.text(
            &shown_p,
            x_cur + 28.0 + (mid_w - pm.width) * 0.5,
            row1_y + 18.0,
            12,
            if cur_is_builtin { Theme::TEXT_PRIMARY } else { Theme::CYAN },
            true,
        );
        if soft_button(
            ui,
            fonts,
            Rect::new(x_cur + sel_w - 26.0, row1_y + 2.0, 24.0, 24.0),
            ">",
            Theme::CYAN,
            false,
        ) && !p_names.is_empty()
        {
            if self.editor_unsaved {
                self.state.perf_settings.save_active_profile();
            }
            let next_i = (cur_p_idx + 1) % p_names.len();
            let target_name = p_names[next_i].0.clone();
            self.state.perf_settings.select_profile(&target_name);
            self.editor_profile_name = target_name;
            self.editor_selected_id = self
                .state
                .perf_settings
                .layout
                .items
                .iter()
                .find(|it| it.kind != OverlayItemKind::Box)
                .map(|it| it.id.clone());
            self.editor_unsaved = false;
            dirty = true;
        }
        x_cur += sel_w + 8.0;

        // Inline rename input for custom profiles (on wide layout)
        if !stacked && !cur_is_builtin {
            let ren_w = 132.0;
            let _ = text_input(
                ui,
                fonts,
                "ov_profile_name",
                Rect::new(x_cur, row1_y, ren_w, 28.0),
                "Nome do perfil...",
                &mut self.editor_profile_name,
                false,
                clip,
            );
            let enter_ren = ui.active_input.as_deref() == Some("ov_profile_name")
                && is_key_pressed(KeyCode::Enter);
            if enter_ren {
                match self
                    .state
                    .perf_settings
                    .rename_active_profile(&self.editor_profile_name.clone())
                {
                    Ok(n) => {
                        toast_msg = Some((format!("Perfil renomeado para '{}'.", n), false));
                        ui.active_input = None;
                        dirty = true;
                    }
                    Err(e) => toast_msg = Some((e, true)),
                }
            }
        }

        // Action Buttons on Row 1: Salvar | Clonar | + Novo | Apagar/Reset
        let del_w = if cur_is_builtin { 74.0 } else { 70.0 };
        let new_w = 66.0;
        let clone_w = 72.0;
        let save_w = 92.0;
        let del_r = Rect::new(tb_r.x + tb_r.w - del_w - 14.0, row1_y, del_w, 28.0);
        let new_r = Rect::new(del_r.x - new_w - 6.0, row1_y, new_w, 28.0);
        let clone_r = Rect::new(new_r.x - clone_w - 6.0, row1_y, clone_w, 28.0);
        let save_r = Rect::new(clone_r.x - save_w - 6.0, row1_y, save_w, 28.0);

        let save_lbl = if self.editor_unsaved {
            "Salvar ●"
        } else {
            "Salvo"
        };
        if button(
            ui,
            fonts,
            save_r,
            save_lbl,
            Theme::EMERALD,
            true,
        ) {
            if !cur_is_builtin
                && !self.editor_profile_name.trim().is_empty()
                && self.editor_profile_name.trim() != self.state.perf_settings.active_profile
            {
                let _ = self
                    .state
                    .perf_settings
                    .rename_active_profile(&self.editor_profile_name.clone());
            }
            self.state.perf_settings.save_active_profile();
            self.editor_unsaved = false;
            dirty = true;
            toast_msg = Some((
                format!(
                    "Perfil '{}' salvo com sucesso!",
                    self.state.perf_settings.active_profile
                ),
                false,
            ));
        }
        if button(ui, fonts, clone_r, "Clonar", Theme::CYAN, false) {
            let new_name = self.state.perf_settings.clone_active_profile();
            self.editor_profile_name = new_name.clone();
            self.editor_unsaved = false;
            dirty = true;
            toast_msg = Some((
                format!("Perfil '{}' criado! Já pode editar e salvar.", new_name),
                false,
            ));
        }
        if button(ui, fonts, new_r, "+ Novo", Theme::INDIGO, false) {
            let new_name = self.state.perf_settings.create_new_profile();
            self.editor_profile_name = new_name.clone();
            self.editor_selected_id = self
                .state
                .perf_settings
                .layout
                .items
                .last()
                .map(|it| it.id.clone());
            self.editor_unsaved = false;
            dirty = true;
            toast_msg = Some((format!("Novo perfil '{}' criado.", new_name), false));
        }
        if button(
            ui,
            fonts,
            del_r,
            if cur_is_builtin { "Resetar" } else { "Apagar" },
            if cur_is_builtin { Theme::AMBER } else { Theme::ROSE },
            false,
        ) {
            let msg = self.state.perf_settings.delete_or_reset_active_profile();
            self.editor_profile_name = self.state.perf_settings.active_profile.clone();
            self.editor_selected_id = self
                .state
                .perf_settings
                .layout
                .items
                .iter()
                .find(|it| it.kind != OverlayItemKind::Box)
                .map(|it| it.id.clone());
            self.editor_unsaved = false;
            dirty = true;
            toast_msg = Some((msg, false));
        }

        // Row 2: Quick Standard Preset Chips + Escala + Opacidade + Move Mode
        let row2_y = tb_r.y + 48.0;
        let presets = OverlayPreset::all();
        if stacked {
            let third = (tb_r.w - 44.0) / 3.0;
            let mut sc = self.state.perf_settings.layout.scale * 100.0;
            if slider_f32(
                ui,
                fonts,
                Rect::new(tb_r.x + 14.0, row2_y, third, 38.0),
                "Escala",
                &format!("{:.0}%", sc),
                &mut sc,
                40.0,
                220.0,
                Theme::CYAN,
            ) {
                self.state.perf_settings.layout.scale = (sc / 100.0).clamp(0.4, 2.2);
                self.state.perf_settings.layout.clamp_to_canvas();
                dirty = true;
            }
            let mut op = (self.state.perf_settings.opacity as f32 / 255.0 * 100.0).clamp(35.0, 100.0);
            if slider_f32(
                ui,
                fonts,
                Rect::new(tb_r.x + 22.0 + third, row2_y, third, 38.0),
                "Opacidade",
                &format!("{:.0}%", op),
                &mut op,
                35.0,
                100.0,
                Theme::INDIGO,
            ) {
                self.state.perf_settings.opacity = ((op / 100.0) * 255.0).round().clamp(90.0, 255.0) as u8;
                dirty = true;
            }
            let mv_r = Rect::new(tb_r.x + 30.0 + third * 2.0, row2_y + 8.0, third, 26.0);
            if soft_button(
                ui,
                fonts,
                mv_r,
                if self.editor_move_all { "Mover: Tudo" } else { "Mover: Item" },
                Theme::EMERALD,
                self.editor_move_all,
            ) {
                self.editor_move_all = !self.editor_move_all;
            }
        } else {
            // Subtle divider between Row 1 and Row 2
            draw_line(
                tb_r.x + 14.0,
                row2_y - 4.0,
                tb_r.x + tb_r.w - 14.0,
                row2_y - 4.0,
                1.0,
                Color::new(0.153, 0.208, 0.310, 0.55),
            );
            fonts.text("PADRÕES:", tb_r.x + 14.0, row2_y + 22.0, 11, Theme::TEXT_MUTED, true);
            let seg_x = tb_r.x + 76.0;
            let bw = 68.0;
            let seg_w = bw * 5.0 + 4.0 * 4.0 + 8.0;
            draw_rounded_rect(Rect::new(seg_x, row2_y + 4.0, seg_w, 28.0), 7.0, Theme::BG_INPUT);
            for (i, pr) in presets.iter().enumerate() {
                let r = Rect::new(seg_x + 4.0 + i as f32 * (bw + 4.0), row2_y + 6.0, bw, 24.0);
                let active = self.state.perf_settings.active_profile == pr.label();
                if soft_button(ui, fonts, r, pr.label(), Theme::CYAN, active) {
                    if self.editor_unsaved {
                        self.state.perf_settings.save_active_profile();
                    }
                    self.state.perf_settings.select_profile(pr.label());
                    self.editor_profile_name = self.state.perf_settings.active_profile.clone();
                    self.editor_selected_id = self
                        .state
                        .perf_settings
                        .layout
                        .items
                        .iter()
                        .find(|it| it.kind != OverlayItemKind::Box)
                        .map(|it| it.id.clone());
                    self.editor_unsaved = false;
                    dirty = true;
                }
            }
            let after_seg = seg_x + seg_w + 14.0;
            let mv_w = 104.0;
            let mv_r = Rect::new(tb_r.x + tb_r.w - mv_w - 14.0, row2_y + 5.0, mv_w, 26.0);
            if soft_button(
                ui,
                fonts,
                mv_r,
                if self.editor_move_all { "Mover: Tudo" } else { "Mover: Item" },
                Theme::EMERALD,
                self.editor_move_all,
            ) {
                self.editor_move_all = !self.editor_move_all;
            }

            let sliders_avail = (mv_r.x - after_seg - 14.0).max(140.0);
            let sw = (sliders_avail - 14.0) * 0.5;
            let mut sc = self.state.perf_settings.layout.scale * 100.0;
            if slider_f32(
                ui,
                fonts,
                Rect::new(after_seg, row2_y, sw, 38.0),
                "Escala",
                &format!("{:.0}%", sc),
                &mut sc,
                40.0,
                220.0,
                Theme::CYAN,
            ) {
                self.state.perf_settings.layout.scale = (sc / 100.0).clamp(0.4, 2.2);
                self.state.perf_settings.layout.clamp_to_canvas();
                dirty = true;
            }
            let mut op = (self.state.perf_settings.opacity as f32 / 255.0 * 100.0).clamp(35.0, 100.0);
            if slider_f32(
                ui,
                fonts,
                Rect::new(after_seg + sw + 14.0, row2_y, sw, 38.0),
                "Opacidade",
                &format!("{:.0}%", op),
                &mut op,
                35.0,
                100.0,
                Theme::INDIGO,
            ) {
                self.state.perf_settings.opacity = ((op / 100.0) * 255.0).round().clamp(90.0, 255.0) as u8;
                dirty = true;
            }
        }

        // 2. Three-Column Workspace: Left (Align + Add + Layers), Center (16:9 Live Preview), Right (Properties)
        let ws_y = tb_r.y + tb_h + 12.0;
        let ws_h = (area.y + area.h - ws_y).max(480.0);
        let gap = if area.w < 1120.0 { 10.0 } else { 12.0 };
        let (left_r, center_r, right_r) = if stacked {
            let lr = Rect::new(area.x, ws_y, area.w, 460.0);
            let cr = Rect::new(area.x, lr.y + lr.h + gap, area.w, 340.0);
            let rr = Rect::new(area.x, cr.y + cr.h + gap, area.w, 470.0);
            (lr, cr, rr)
        } else {
            let lw = if area.w < 1120.0 { 198.0 } else { 216.0 };
            let rw = if area.w < 1120.0 { 222.0 } else { 244.0 };
            let cw = (area.w - lw - rw - gap * 2.0).max(280.0);
            (
                Rect::new(area.x, ws_y, lw, ws_h),
                Rect::new(area.x + lw + gap, ws_y, cw, ws_h),
                Rect::new(area.x + lw + gap + cw + gap, ws_y, rw, ws_h),
            )
        };

        // ==================== LEFT PANEL: CLEAN SEGMENTED ALIGN + ADD + LAYERS ====================
        draw_card(left_r, Theme::BG_CARD, Theme::BORDER);
        let lx = left_r.x + 12.0;
        let lw = left_r.w - 24.0;
        let mut ly = left_r.y + 19.0;

        fonts.text("ALINHAMENTO", lx, ly, 11, Theme::TEXT_MUTED, true);
        ly += 8.0;
        let align_box = Rect::new(lx, ly, lw, 78.0);
        draw_rounded_rect(align_box, 8.0, Theme::BG_INPUT);
        let align_glyphs: [(&str, i32, i32); 9] = [
            ("T. Esq", -1, -1),
            ("Topo", 0, -1),
            ("T. Dir", 1, -1),
            ("Esq.", -1, 0),
            ("Centro", 0, 0),
            ("Dir.", 1, 0),
            ("I. Esq", -1, 1),
            ("Base", 0, 1),
            ("I. Dir", 1, 1),
        ];
        let ag = 3.0;
        let abw = (lw - 8.0 - ag * 2.0) / 3.0;
        for (i, (glyph, hx, hy)) in align_glyphs.iter().enumerate() {
            let col = i % 3;
            let row = i / 3;
            let r = Rect::new(
                lx + 4.0 + col as f32 * (abw + ag),
                ly + 4.0 + row as f32 * 24.0,
                abw,
                21.0,
            );
            if soft_button(ui, fonts, r, glyph, Theme::CYAN, false) {
                self.state.perf_settings.layout.align_to(*hx, *hy);
                dirty = true;
            }
        }
        ly += 84.0;

        // Clean recessed global X/Y stepper bar
        let ox_i = self.state.perf_settings.layout.offset_x.round() as i32;
        let oy_i = self.state.perf_settings.layout.offset_y.round() as i32;
        fonts.text(
            &format!("Posição: X {:+}  Y {:+}", ox_i, oy_i),
            lx,
            ly + 10.0,
            11,
            Theme::TEXT_MUTED,
            false,
        );
        ly += 15.0;
        draw_rounded_rect(Rect::new(lx, ly, lw, 26.0), 7.0, Theme::BG_INPUT);
        let nbw = (lw - 8.0 - 12.0) / 5.0;
        if soft_button(ui, fonts, Rect::new(lx + 4.0, ly + 3.0, nbw, 20.0), "X-", Theme::CYAN, false) {
            self.state.perf_settings.layout.offset_x -= 10.0;
            self.state.perf_settings.layout.clamp_to_canvas();
            dirty = true;
        }
        if soft_button(ui, fonts, Rect::new(lx + 4.0 + (nbw + 3.0), ly + 3.0, nbw, 20.0), "X+", Theme::CYAN, false) {
            self.state.perf_settings.layout.offset_x += 10.0;
            self.state.perf_settings.layout.clamp_to_canvas();
            dirty = true;
        }
        if soft_button(ui, fonts, Rect::new(lx + 4.0 + (nbw + 3.0) * 2.0, ly + 3.0, nbw, 20.0), "Y-", Theme::CYAN, false) {
            self.state.perf_settings.layout.offset_y -= 10.0;
            self.state.perf_settings.layout.clamp_to_canvas();
            dirty = true;
        }
        if soft_button(ui, fonts, Rect::new(lx + 4.0 + (nbw + 3.0) * 3.0, ly + 3.0, nbw, 20.0), "Y+", Theme::CYAN, false) {
            self.state.perf_settings.layout.offset_y += 10.0;
            self.state.perf_settings.layout.clamp_to_canvas();
            dirty = true;
        }
        if soft_button(ui, fonts, Rect::new(lx + 4.0 + (nbw + 3.0) * 4.0, ly + 3.0, nbw, 20.0), "0,0", Theme::AMBER, false) {
            self.state.perf_settings.layout.offset_x = 0.0;
            self.state.perf_settings.layout.offset_y = 0.0;
            self.state.perf_settings.layout.clamp_to_canvas();
            dirty = true;
        }
        ly += 34.0;

        fonts.text("ADICIONAR", lx, ly + 8.0, 11, Theme::TEXT_MUTED, true);
        ly += 15.0;

        let add_box = Rect::new(lx, ly, lw, 102.0);
        draw_rounded_rect(add_box, 8.0, Theme::BG_INPUT);
        let add_defs: [(&str, OverlayItemKind); 6] = [
            ("+ Valor", OverlayItemKind::Value),
            ("+ Barra", OverlayItemKind::Bar),
            ("+ Gráfico", OverlayItemKind::Graph),
            ("+ Caixa", OverlayItemKind::Box),
            ("+ Texto", OverlayItemKind::Text),
            ("+ Relógio", OverlayItemKind::Clock),
        ];
        let aw2 = (lw - 11.0) * 0.5;
        let mut add_kind: Option<OverlayItemKind> = None;
        for (i, (lbl, kind)) in add_defs.iter().enumerate() {
            let r = Rect::new(
                lx + 4.0 + (i % 2) as f32 * (aw2 + 3.0),
                ly + 4.0 + (i / 2) as f32 * 24.0,
                aw2,
                21.0,
            );
            if soft_button(ui, fonts, r, lbl, Theme::EMERALD, false) {
                add_kind = Some(*kind);
            }
        }
        if soft_button(
            ui,
            fonts,
            Rect::new(lx + 4.0, ly + 76.0, lw - 8.0, 21.0),
            "+ Nome da Conta / Janela",
            Theme::CYAN,
            false,
        ) {
            add_kind = Some(OverlayItemKind::AccountName);
        }
        ly += 110.0;

        if let Some(kind) = add_kind {
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis();
            let id = format!("it-{}", ts % 1_000_000);
            let n = self.state.perf_settings.layout.items.len() as f32;
            let new_item = match kind {
                OverlayItemKind::Value => OverlayItem::make_val(
                    &id,
                    OverlaySensor::GpuTemp,
                    "GPU",
                    "°C",
                    36.0,
                    40.0 + (n * 18.0) % 180.0,
                    15.0,
                    [56, 189, 248],
                ),
                OverlayItemKind::Bar => OverlayItem {
                    id: id.clone(),
                    kind: OverlayItemKind::Bar,
                    visible: true,
                    sensor: OverlaySensor::GpuLoad,
                    custom_sensor_id: None,
                    custom_sensor_name: String::new(),
                    x: 36.0,
                    y: 120.0 + (n * 14.0) % 140.0,
                    width: 210.0,
                    height: 10.0,
                    label: "GPU".to_string(),
                    show_label: true,
                    unit: "%".to_string(),
                    show_unit: true,
                    font_size: 12.0,
                    bold: true,
                    color_rgb: [56, 189, 248],
                    label_rgb: [148, 163, 184],
                    bg_rgba: [0, 0, 0, 0],
                    border_rgb: None,
                    corner_radius: 5.0,
                    min_val: 0.0,
                    max_val: 100.0,
                    warn_above: None,
                    warn_below: None,
                },
                OverlayItemKind::Graph => OverlayItem {
                    id: id.clone(),
                    kind: OverlayItemKind::Graph,
                    visible: true,
                    sensor: OverlaySensor::Frametime,
                    custom_sensor_id: None,
                    custom_sensor_name: String::new(),
                    x: 36.0,
                    y: 80.0,
                    width: 220.0,
                    height: 40.0,
                    label: "Frametime".to_string(),
                    show_label: true,
                    unit: "ms".to_string(),
                    show_unit: true,
                    font_size: 11.0,
                    bold: true,
                    color_rgb: [56, 189, 248],
                    label_rgb: [148, 163, 184],
                    bg_rgba: [22, 32, 51, 190],
                    border_rgb: Some([39, 53, 79]),
                    corner_radius: 6.0,
                    min_val: 0.0,
                    max_val: 35.0,
                    warn_above: Some(25.0),
                    warn_below: None,
                },
                OverlayItemKind::Box => OverlayItem {
                    id: id.clone(),
                    kind: OverlayItemKind::Box,
                    visible: true,
                    sensor: OverlaySensor::Fps,
                    custom_sensor_id: None,
                    custom_sensor_name: String::new(),
                    x: 20.0,
                    y: 20.0,
                    width: 240.0,
                    height: 150.0,
                    label: String::new(),
                    show_label: false,
                    unit: String::new(),
                    show_unit: false,
                    font_size: 14.0,
                    bold: false,
                    color_rgb: [241, 245, 249],
                    label_rgb: [148, 163, 184],
                    bg_rgba: [11, 16, 27, 210],
                    border_rgb: Some([56, 189, 248]),
                    corner_radius: 10.0,
                    min_val: 0.0,
                    max_val: 100.0,
                    warn_above: None,
                    warn_below: None,
                },
                OverlayItemKind::Text => OverlayItem {
                    id: id.clone(),
                    kind: OverlayItemKind::Text,
                    visible: true,
                    sensor: OverlaySensor::Fps,
                    custom_sensor_id: None,
                    custom_sensor_name: String::new(),
                    x: 36.0,
                    y: 36.0,
                    width: 120.0,
                    height: 22.0,
                    label: "RbxMulti HUD".to_string(),
                    show_label: true,
                    unit: String::new(),
                    show_unit: false,
                    font_size: 14.0,
                    bold: true,
                    color_rgb: [241, 245, 249],
                    label_rgb: [148, 163, 184],
                    bg_rgba: [0, 0, 0, 0],
                    border_rgb: None,
                    corner_radius: 4.0,
                    min_val: 0.0,
                    max_val: 100.0,
                    warn_above: None,
                    warn_below: None,
                },
                OverlayItemKind::Clock => OverlayItem {
                    id: id.clone(),
                    kind: OverlayItemKind::Clock,
                    visible: true,
                    sensor: OverlaySensor::Fps,
                    custom_sensor_id: None,
                    custom_sensor_name: String::new(),
                    x: 180.0,
                    y: 24.0,
                    width: 72.0,
                    height: 20.0,
                    label: String::new(),
                    show_label: false,
                    unit: String::new(),
                    show_unit: false,
                    font_size: 13.0,
                    bold: true,
                    color_rgb: [148, 163, 184],
                    label_rgb: [148, 163, 184],
                    bg_rgba: [0, 0, 0, 0],
                    border_rgb: None,
                    corner_radius: 4.0,
                    min_val: 0.0,
                    max_val: 100.0,
                    warn_above: None,
                    warn_below: None,
                },
                OverlayItemKind::AccountName => OverlayItem {
                    id: id.clone(),
                    kind: OverlayItemKind::AccountName,
                    visible: true,
                    sensor: OverlaySensor::Fps,
                    custom_sensor_id: None,
                    custom_sensor_name: String::new(),
                    x: 24.0,
                    y: 22.0,
                    width: 150.0,
                    height: 20.0,
                    label: String::new(),
                    show_label: false,
                    unit: String::new(),
                    show_unit: false,
                    font_size: 12.0,
                    bold: true,
                    color_rgb: [56, 189, 248],
                    label_rgb: [148, 163, 184],
                    bg_rgba: [0, 0, 0, 0],
                    border_rgb: None,
                    corner_radius: 4.0,
                    min_val: 0.0,
                    max_val: 100.0,
                    warn_above: None,
                    warn_below: None,
                },
            };
            if kind == OverlayItemKind::Box {
                self.state.perf_settings.layout.items.insert(0, new_item);
            } else {
                self.state.perf_settings.layout.items.push(new_item);
            }
            self.editor_selected_id = Some(id);
            dirty = true;
        }

        // Layer List (front to back)
        draw_line(lx, ly, lx + lw, ly, 1.0, Theme::BORDER);
        ly += 14.0;
        fonts.text(
            &format!("CAMADAS ({})", self.state.perf_settings.layout.items.len()),
            lx,
            ly,
            11,
            Theme::TEXT_MUTED,
            true,
        );
        ly += 8.0;

        let layer_btns_h = 28.0;
        let list_h = (left_r.y + left_r.h - ly - layer_btns_h - 14.0).max(74.0);
        let list_r = Rect::new(lx, ly, lw, list_h);
        draw_rounded_rect(list_r, 6.0, Theme::BG_INPUT);

        let item_count = self.state.perf_settings.layout.items.len();
        let row_h = 24.0;
        let max_scroll = ((item_count as f32) * row_h - list_h + 6.0).max(0.0);
        if ui.hovered(list_r) && ui.scroll_delta.abs() > 0.001 {
            self.editor_list_scroll =
                (self.editor_list_scroll - ui.scroll_delta * 44.0).clamp(0.0, max_scroll);
        } else {
            self.editor_list_scroll = self.editor_list_scroll.min(max_scroll);
        }

        let right_clicked = is_mouse_button_pressed(MouseButton::Right);
        let mut click_select_id: Option<String> = None;
        let mut click_vis_idx: Option<usize> = None;
        let mut delete_item_idx: Option<usize> = None;
        for (rev_i, orig_idx) in (0..item_count).rev().enumerate() {
            let iy = list_r.y + 3.0 + (rev_i as f32) * row_h - self.editor_list_scroll;
            if iy < list_r.y + 1.0 || iy + row_h > list_r.y + list_r.h - 1.0 {
                continue;
            }
            let it = &self.state.perf_settings.layout.items[orig_idx];
            let selected = self.editor_selected_id.as_deref() == Some(it.id.as_str());
            let rr = Rect::new(list_r.x + 3.0, iy, list_r.w - 6.0, row_h - 2.0);
            let row_hov = ui.hovered(rr);
            if selected {
                draw_rounded_rect(rr, 4.0, Theme::mix(Theme::BG_CARD_ALT, Theme::CYAN, 0.28));
            } else if row_hov {
                draw_rounded_rect(rr, 4.0, Theme::BG_CARD_ALT);
            }

            let dot_r = Rect::new(rr.x + 4.0, rr.y + 4.0, 14.0, 14.0);
            let del_r = Rect::new(rr.x + rr.w - 19.0, rr.y + 3.0, 16.0, 16.0);
            let del_hov = ui.hovered(del_r);
            draw_rounded_rect(
                dot_r,
                4.0,
                if it.visible {
                    Theme::EMERALD
                } else {
                    Theme::BG_APP
                },
            );
            if del_hov {
                draw_rounded_rect(del_r, 4.0, Theme::mix(Theme::BG_CARD, Theme::ROSE, 0.35));
            }
            fonts.text(
                "x",
                del_r.x + 5.0,
                del_r.y + 12.0,
                11,
                if del_hov { Theme::ROSE } else { Theme::TEXT_MUTED },
                true,
            );

            if del_hov && ui.clicked {
                delete_item_idx = Some(orig_idx);
            } else if row_hov && right_clicked {
                delete_item_idx = Some(orig_idx);
            } else if ui.hovered(dot_r) && ui.clicked {
                click_vis_idx = Some(orig_idx);
            } else if row_hov && ui.clicked {
                click_select_id = Some(it.id.clone());
            }

            fonts.text(
                &truncate_for_width(fonts, &it.describe(), (rr.w - 46.0).max(40.0), 11),
                rr.x + 22.0,
                rr.y + 15.0,
                11,
                if !it.visible {
                    Theme::TEXT_MUTED
                } else if selected {
                    Theme::TEXT_PRIMARY
                } else {
                    Theme::TEXT_SECONDARY
                },
                selected,
            );
        }

        if let Some(id) = click_select_id {
            self.editor_selected_id = Some(id);
            self.editor_move_all = false;
            ui.active_input = None;
        }
        if let Some(idx) = click_vis_idx {
            if let Some(it) = self.state.perf_settings.layout.items.get_mut(idx) {
                it.visible = !it.visible;
                dirty = true;
            }
        }
        if let Some(idx) = delete_item_idx {
            if idx < self.state.perf_settings.layout.items.len() {
                let removed = self.state.perf_settings.layout.items.remove(idx);
                if self.editor_selected_id.as_deref() == Some(removed.id.as_str()) {
                    self.editor_selected_id = self
                        .state
                        .perf_settings
                        .layout
                        .items
                        .last()
                        .map(|it| it.id.clone());
                }
                toast_msg = Some((format!("Elemento '{}' apagado.", removed.describe()), false));
                dirty = true;
            }
        }

        // Layer action buttons in clean recessed bar: ▲ | ▼ | Dup | Del
        let lb_y = list_r.y + list_r.h + 6.0;
        draw_rounded_rect(Rect::new(lx, lb_y, lw, 26.0), 7.0, Theme::BG_INPUT);
        let lb_w = (lw - 8.0 - 9.0) / 4.0;
        let sel_idx = self.editor_selected_id.as_deref().and_then(|sid| {
            self.state
                .perf_settings
                .layout
                .items
                .iter()
                .position(|it| it.id == sid)
        });
        if soft_button(ui, fonts, Rect::new(lx + 4.0, lb_y + 3.0, lb_w, 20.0), "▲", Theme::CYAN, false) {
            if let Some(i) = sel_idx {
                if i + 1 < self.state.perf_settings.layout.items.len() {
                    self.state.perf_settings.layout.items.swap(i, i + 1);
                    dirty = true;
                }
            }
        }
        if soft_button(ui, fonts, Rect::new(lx + 4.0 + (lb_w + 3.0), lb_y + 3.0, lb_w, 20.0), "▼", Theme::CYAN, false) {
            if let Some(i) = sel_idx {
                if i > 0 {
                    self.state.perf_settings.layout.items.swap(i, i - 1);
                    dirty = true;
                }
            }
        }
        if soft_button(ui, fonts, Rect::new(lx + 4.0 + (lb_w + 3.0) * 2.0, lb_y + 3.0, lb_w, 20.0), "Dup", Theme::INDIGO, false) {
            if let Some(i) = sel_idx {
                let mut cloned = self.state.perf_settings.layout.items[i].clone();
                let ts = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis();
                cloned.id = format!("dup-{}", ts % 1_000_000);
                cloned.x += 16.0;
                cloned.y += 16.0;
                let new_id = cloned.id.clone();
                self.state.perf_settings.layout.items.push(cloned);
                self.editor_selected_id = Some(new_id);
                dirty = true;
            }
        }
        if soft_button(ui, fonts, Rect::new(lx + 4.0 + (lb_w + 3.0) * 3.0, lb_y + 3.0, lb_w, 20.0), "Del", Theme::ROSE, false) {
            if let Some(i) = sel_idx {
                self.state.perf_settings.layout.items.remove(i);
                self.editor_selected_id = self
                    .state
                    .perf_settings
                    .layout
                    .items
                    .last()
                    .map(|it| it.id.clone());
                dirty = true;
            }
        }

        // ==================== CENTER PANEL: LIVE 16:9 INTERACTIVE PREVIEW CANVAS ====================
        // Always clamp layout inside the 16:9 editing canvas so the overlay can never escape!
        self.state.perf_settings.layout.clamp_to_canvas();

        draw_card(center_r, Theme::BG_CARD, Theme::BORDER);
        fonts.text(
            &truncate_for_width(
                fonts,
                "PRÉ-VISUALIZAÇÃO 16:9 (ARRASTE • CANTOS P/ TAMANHO • BOTÃO DIREITO APAGA)",
                center_r.w - 28.0,
                11,
            ),
            center_r.x + 14.0,
            center_r.y + 20.0,
            11,
            Theme::TEXT_SECONDARY,
            true,
        );

        let bottom_strip_h = 54.0;
        let avail_w = (center_r.w - 20.0).max(160.0);
        let avail_h = (center_r.h - 32.0 - bottom_strip_h - 10.0).max(120.0);
        let fit_w = avail_w.min(avail_h * (16.0 / 9.0));
        let fit_h = fit_w * (9.0 / 16.0);
        let canvas_r = Rect::new(
            center_r.x + (center_r.w - fit_w) * 0.5,
            center_r.y + 28.0 + (avail_h - fit_h) * 0.5,
            fit_w,
            fit_h,
        );

        // Sleek, noise-free dark studio viewport (calm surface, ultra-subtle guides only while interacting)
        draw_rounded_rect(
            Rect::new(canvas_r.x - 1.0, canvas_r.y - 1.0, canvas_r.w + 2.0, canvas_r.h + 2.0),
            10.0,
            Color::new(0.18, 0.25, 0.37, 0.9),
        );
        draw_rounded_rect(canvas_r, 9.0, Color::new(0.036, 0.055, 0.094, 1.0));

        let px_per_unit = canvas_r.w / OverlayLayout::DESIGN_W;
        let actively_moving = self.editor_dragging || self.editor_resize_corner.is_some();
        let guide_alpha = if actively_moving { 0.08 } else { 0.024 };
        let guide_col = Color::new(0.55, 0.72, 0.95, guide_alpha);
        // Clean rule-of-thirds + center guides instead of noisy checkerboard grid
        for frac in [1.0 / 3.0, 0.5, 2.0 / 3.0] {
            let x = canvas_r.x + canvas_r.w * frac;
            let y = canvas_r.y + canvas_r.h * frac;
            draw_line(x, canvas_r.y + 8.0, x, canvas_r.y + canvas_r.h - 8.0, 1.0, guide_col);
            draw_line(canvas_r.x + 8.0, y, canvas_r.x + canvas_r.w - 8.0, y, 1.0, guide_col);
        }

        // Compute unified proportional preview scale so windowed mode NEVER squishes or overlaps text!
        let raw_bounds = self
            .state
            .perf_settings
            .layout
            .raw_visible_bounds()
            .unwrap_or((12.0, 12.0, 260.0, 180.0));
        let raw_origin = (raw_bounds.0, raw_bounds.1);
        let raw_w = (raw_bounds.2 - raw_bounds.0).max(20.0);
        let raw_h = (raw_bounds.3 - raw_bounds.1).max(16.0);
        let ov_scale = self.state.perf_settings.layout.scale.clamp(0.4, 2.2);
        let ov_alpha = (self.state.perf_settings.opacity as f32 / 255.0).clamp(0.35, 1.0);
        let true_eff_px = px_per_unit * ov_scale;
        let max_fit_px = ((canvas_r.w - 10.0) / raw_w)
            .min((canvas_r.h - 10.0) / raw_h)
            .max(0.28);
        let eff_px = true_eff_px.max(0.72).min(max_fit_px);
        let vis_group_w = raw_w * eff_px;
        let vis_group_h = raw_h * eff_px;
        let design_min_x = raw_origin.0 + self.state.perf_settings.layout.offset_x;
        let design_min_y = raw_origin.1 + self.state.perf_settings.layout.offset_y;
        let max_design_slack_x = (OverlayLayout::DESIGN_W - 8.0 - raw_w * ov_scale).max(0.0);
        let max_design_slack_y = (OverlayLayout::DESIGN_H - 8.0 - raw_h * ov_scale).max(0.0);
        let frac_x = if max_design_slack_x > 1.0 {
            ((design_min_x - 4.0) / max_design_slack_x).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let frac_y = if max_design_slack_y > 1.0 {
            ((design_min_y - 4.0) / max_design_slack_y).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let canvas_slack_x = (canvas_r.w - 8.0 - vis_group_w).max(0.0);
        let canvas_slack_y = (canvas_r.h - 8.0 - vis_group_h).max(0.0);
        let gx_screen = canvas_r.x + 4.0 + frac_x * canvas_slack_x;
        let gy_screen = canvas_r.y + 4.0 + frac_y * canvas_slack_y;
        let group_screen_r = if self.state.perf_settings.layout.raw_visible_bounds().is_some() {
            Some(Rect::new(gx_screen, gy_screen, vis_group_w, vis_group_h))
        } else {
            None
        };

        let preview_acc_lbl = self
            .state
            .accounts
            .first()
            .map(|a| format!("Janela #1 (@{})", a.username))
            .unwrap_or_else(|| "Janela #1 (@Jogador)".to_string());
        let clock_now = perf_monitor::local_clock_hms();
        let preview_fps_hint = if self.state.fps_settings.enabled {
            Some(self.state.fps_settings.target_fps)
        } else {
            Some(60)
        };

        let mut item_rects: Vec<(usize, Rect)> = Vec::new();
        for (idx, it) in self.state.perf_settings.layout.items.iter().enumerate() {
            if !it.visible {
                continue;
            }
            let (bw, bh) = it.estimated_bounds();
            let ix = gx_screen + (it.x - raw_origin.0) * eff_px;
            let iy = gy_screen + (it.y - raw_origin.1) * eff_px;
            let iw = bw * eff_px;
            let ih = bh * eff_px;
            let r = Rect::new(ix, iy, iw, ih);
            item_rects.push((idx, r));

            let (val_num, val_str) =
                perf_monitor::read_item_sensor_value(it, snap, 0, preview_fps_hint);
            let mut rgb = it.color_rgb;
            if let Some(v) = val_num {
                if it.warn_above.map_or(false, |hi| v >= hi)
                    || it.warn_below.map_or(false, |lo| v <= lo)
                {
                    rgb = [244, 63, 94];
                }
            }
            let val_col = Color::new(
                rgb[0] as f32 / 255.0,
                rgb[1] as f32 / 255.0,
                rgb[2] as f32 / 255.0,
                ov_alpha,
            );
            let lbl_col = Color::new(
                it.label_rgb[0] as f32 / 255.0,
                it.label_rgb[1] as f32 / 255.0,
                it.label_rgb[2] as f32 / 255.0,
                ov_alpha,
            );
            let fsz = ((it.font_size * eff_px).round() as u16).clamp(8, 34);

            match it.kind {
                OverlayItemKind::Box => {
                    let bg_a = (it.bg_rgba[3] as f32 / 255.0) * ov_alpha;
                    let bg_c = Color::new(
                        it.bg_rgba[0] as f32 / 255.0,
                        it.bg_rgba[1] as f32 / 255.0,
                        it.bg_rgba[2] as f32 / 255.0,
                        bg_a.max(0.18),
                    );
                    let rad = (it.corner_radius * eff_px).clamp(0.0, 18.0);
                    if let Some(bd) = it.border_rgb {
                        let bdc = Color::new(
                            bd[0] as f32 / 255.0,
                            bd[1] as f32 / 255.0,
                            bd[2] as f32 / 255.0,
                            ov_alpha * 0.85,
                        );
                        draw_rounded_rect(
                            Rect::new(r.x - 1.0, r.y - 1.0, r.w + 2.0, r.h + 2.0),
                            rad + 1.0,
                            bdc,
                        );
                    }
                    draw_rounded_rect(r, rad, bg_c);
                }
                OverlayItemKind::Graph => {
                    let bg_c = Color::new(
                        it.bg_rgba[0] as f32 / 255.0,
                        it.bg_rgba[1] as f32 / 255.0,
                        it.bg_rgba[2] as f32 / 255.0,
                        (it.bg_rgba[3] as f32 / 255.0).max(0.55) * ov_alpha,
                    );
                    let rad = (it.corner_radius * eff_px).clamp(3.0, 12.0);
                    draw_rounded_rect(r, rad, bg_c);
                    let top_pad = (fsz as f32 + 4.0).min(r.h * 0.48);
                    let gx0 = r.x + 4.0;
                    let gy0 = r.y + top_pad;
                    let gw = (r.w - 8.0).max(6.0);
                    let gh = (r.h - top_pad - 3.0).max(6.0);
                    let ref_c = Color::new(1.0, 1.0, 1.0, 0.08 * ov_alpha);
                    for f_ref in [0.33, 0.66] {
                        let ly = gy0 + gh * f_ref;
                        draw_line(gx0, ly, gx0 + gw, ly, 1.0, ref_c);
                    }
                    let hist_raw = perf_monitor::sensor_history(it.sensor, snap);
                    let demo_ft: [f32; 16] = [
                        16.4, 16.7, 16.5, 16.9, 16.6, 16.4, 17.2, 16.7, 16.5, 16.6, 16.8, 16.5,
                        16.4, 16.9, 16.6, 16.6,
                    ];
                    let hist: &[f32] = if hist_raw.len() >= 2 {
                        hist_raw
                    } else {
                        &demo_ft
                    };
                    let mut sorted = hist.to_vec();
                    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                    let med = sorted[sorted.len() / 2];
                    let p95 = sorted[((sorted.len() as f32 * 0.95) as usize).min(sorted.len() - 1)];
                    let min_v = it.min_val;
                    let max_v = if it.sensor == OverlaySensor::Frametime {
                        (med * 2.0).max(p95 * 1.25).clamp(16.0, 65.0)
                    } else {
                        sorted
                            .last()
                            .copied()
                            .unwrap_or(it.max_val)
                            .max(it.max_val.max(1.0))
                    };
                    let span = (max_v - min_v).max(0.1);
                    let n = hist.len();
                    let bottom_y = gy0 + gh;
                    let fill_col = Color::new(val_col.r, val_col.g, val_col.b, 0.22 * ov_alpha);
                    let mut prev_pt: Option<(f32, f32)> = None;
                    for (hi, &v) in hist.iter().enumerate() {
                        let fx = hi as f32 / (n - 1) as f32;
                        let fy = ((v - min_v) / span).clamp(0.06, 0.96);
                        let px = gx0 + fx * gw;
                        let py = gy0 + (1.0 - fy) * gh;
                        if let Some((px0, py0)) = prev_pt {
                            // Shaded area fill beneath the frametime curve
                            draw_triangle(
                                vec2(px0, py0),
                                vec2(px, py),
                                vec2(px, bottom_y),
                                fill_col,
                            );
                            draw_triangle(
                                vec2(px0, py0),
                                vec2(px, bottom_y),
                                vec2(px0, bottom_y),
                                fill_col,
                            );
                            draw_line(px0, py0, px, py, 1.8, val_col);
                        }
                        prev_pt = Some((px, py));
                    }
                    let mut txt = String::new();
                    if it.show_label && !it.label.is_empty() {
                        txt.push_str(&it.label);
                        txt.push(' ');
                    }
                    txt.push_str(&val_str);
                    if it.show_unit && !it.unit.is_empty() {
                        txt.push(' ');
                        txt.push_str(&it.unit);
                    }
                    fonts.text(&txt, r.x + 5.0, r.y + fsz as f32 + 1.0, fsz, val_col, true);
                }
                OverlayItemKind::Bar => {
                    if it.show_label && !it.label.is_empty() {
                        fonts.text(&it.label, r.x, r.y + fsz as f32, fsz, lbl_col, false);
                    }
                    let vtxt = if it.show_unit && !it.unit.is_empty() {
                        format!("{}{}", val_str, it.unit)
                    } else {
                        val_str
                    };
                    let vm = fonts.measure(&vtxt, fsz, it.bold);
                    fonts.text(
                        &vtxt,
                        (r.x + r.w - vm.width).max(r.x),
                        r.y + fsz as f32,
                        fsz,
                        val_col,
                        it.bold,
                    );
                    let bar_y = r.y + fsz as f32 + 4.0;
                    let bar_h = (it.height * eff_px).clamp(4.0, 18.0);
                    let track = Rect::new(r.x, bar_y, r.w, bar_h);
                    draw_rounded_rect(track, bar_h * 0.5, Color::new(0.12, 0.16, 0.24, ov_alpha));
                    let frac = val_num
                        .map(|v| {
                            ((v - it.min_val) / (it.max_val - it.min_val).max(0.1)).clamp(0.0, 1.0)
                        })
                        .unwrap_or(0.0);
                    if frac > 0.01 {
                        draw_rounded_rect(
                            Rect::new(r.x, bar_y, (r.w * frac).max(bar_h), bar_h),
                            bar_h * 0.5,
                            val_col,
                        );
                    }
                }
                OverlayItemKind::Value
                | OverlayItemKind::Text
                | OverlayItemKind::Clock
                | OverlayItemKind::AccountName => {
                    let full = match it.kind {
                        OverlayItemKind::Text => it.label.clone(),
                        OverlayItemKind::Clock => clock_now.clone(),
                        OverlayItemKind::AccountName => {
                            truncate_for_width(fonts, &preview_acc_lbl, (r.w - 6.0).max(40.0), fsz)
                        }
                        _ => {
                            let mut s = String::new();
                            if it.show_label && !it.label.is_empty() {
                                s.push_str(&it.label);
                                s.push(' ');
                            }
                            s.push_str(&val_str);
                            if it.show_unit && !it.unit.is_empty() {
                                if it.unit != "%" && it.unit != "°C" {
                                    s.push(' ');
                                }
                                s.push_str(&it.unit);
                            }
                            s
                        }
                    };
                    fonts.text(
                        &full,
                        r.x + 1.0,
                        r.y + fsz as f32 + 2.0,
                        fsz,
                        Color::new(0.02, 0.03, 0.06, ov_alpha * 0.9),
                        it.bold,
                    );
                    fonts.text(&full, r.x, r.y + fsz as f32 + 1.0, fsz, val_col, it.bold);
                }
            }
        }

        // Compute group bounding rect & 4 Windows-style corner resize handles on the 16:9 canvas
        let group_bounds_opt = self.state.perf_settings.layout.visible_bounds();
        let hs = 10.0;
        let corner_handles: Option<[Rect; 4]> = group_screen_r.map(|gr| {
            [
                Rect::new(gr.x - hs * 0.5, gr.y - hs * 0.5, hs, hs), // 0: Top-Left
                Rect::new(gr.x + gr.w - hs * 0.5, gr.y - hs * 0.5, hs, hs), // 1: Top-Right
                Rect::new(gr.x - hs * 0.5, gr.y + gr.h - hs * 0.5, hs, hs), // 2: Bottom-Left
                Rect::new(gr.x + gr.w - hs * 0.5, gr.y + gr.h - hs * 0.5, hs, hs), // 3: Bottom-Right
            ]
        });

        // Right-click directly on any element in the 16:9 canvas deletes it immediately!
        if right_clicked && ui.hovered(canvas_r) {
            let mut hit_idx: Option<usize> = None;
            for pass in 0..2 {
                for &(idx, r) in item_rects.iter().rev() {
                    let is_box =
                        self.state.perf_settings.layout.items[idx].kind == OverlayItemKind::Box;
                    if (pass == 0 && is_box) || (pass == 1 && !is_box) {
                        continue;
                    }
                    if r.contains(ui.mouse) {
                        hit_idx = Some(idx);
                        break;
                    }
                }
                if hit_idx.is_some() {
                    break;
                }
            }
            if let Some(idx) = hit_idx {
                if idx < self.state.perf_settings.layout.items.len() {
                    let removed = self.state.perf_settings.layout.items.remove(idx);
                    item_rects.clear();
                    if self.editor_selected_id.as_deref() == Some(removed.id.as_str()) {
                        self.editor_selected_id = self
                            .state
                            .perf_settings
                            .layout
                            .items
                            .last()
                            .map(|it| it.id.clone());
                    }
                    self.editor_dragging = false;
                    self.editor_resize_corner = None;
                    toast_msg = Some((format!("Elemento '{}' apagado.", removed.describe()), false));
                    dirty = true;
                }
            }
        }

        // Delete key removes the currently selected overlay element (when not typing in a text box)
        if ui.active_input.is_none() && is_key_pressed(KeyCode::Delete) {
            if let Some(sid) = self.editor_selected_id.clone() {
                if let Some(idx) = self
                    .state
                    .perf_settings
                    .layout
                    .items
                    .iter()
                    .position(|it| it.id == sid)
                {
                    let removed = self.state.perf_settings.layout.items.remove(idx);
                    item_rects.clear();
                    self.editor_selected_id = self
                        .state
                        .perf_settings
                        .layout
                        .items
                        .last()
                        .map(|it| it.id.clone());
                    toast_msg = Some((format!("Elemento '{}' apagado.", removed.describe()), false));
                    dirty = true;
                }
            }
        }

        // Handle Mouse Corner Resize + Drag & Drop inside the 16:9 Preview Canvas!
        if ui.clicked {
            let mut hit_corner: Option<u8> = None;
            if let Some(handles) = corner_handles {
                for (ci, hr) in handles.iter().enumerate() {
                    // Generous 4px hit padding so corner handles are effortless to grab like a Windows window
                    let hit_r = Rect::new(hr.x - 4.0, hr.y - 4.0, hr.w + 8.0, hr.h + 8.0);
                    if hit_r.contains(ui.mouse) {
                        hit_corner = Some(ci as u8);
                        break;
                    }
                }
            }
            if let (Some(corner), Some((gx0, gy0, gx1, gy1))) = (hit_corner, group_bounds_opt) {
                ui.active_input = None;
                self.editor_resize_corner = Some(corner);
                self.editor_dragging = false;
                self.editor_dragging_all = false;
                self.editor_resize_anchor = match corner {
                    0 => (gx1, gy1), // Top-Left dragged -> Bottom-Right fixed
                    1 => (gx0, gy1), // Top-Right dragged -> Bottom-Left fixed
                    2 => (gx1, gy0), // Bottom-Left dragged -> Top-Right fixed
                    _ => (gx0, gy0), // Bottom-Right dragged -> Top-Left fixed
                };
            } else if ui.hovered(canvas_r) {
                ui.active_input = None;
                self.editor_resize_corner = None;
                if self.editor_move_all {
                    self.editor_dragging = true;
                    self.editor_dragging_all = true;
                    self.editor_drag_start = ui.mouse;
                    self.editor_drag_orig = (
                        self.state.perf_settings.layout.offset_x,
                        self.state.perf_settings.layout.offset_y,
                    );
                } else {
                    // Hit-test front-to-back, prioritizing non-Box elements over Box backgrounds
                    let mut hit_idx: Option<usize> = None;
                    for pass in 0..2 {
                        for &(idx, r) in item_rects.iter().rev() {
                            let Some(item) = self.state.perf_settings.layout.items.get(idx) else {
                                continue;
                            };
                            let is_box = item.kind == OverlayItemKind::Box;
                            if (pass == 0 && is_box) || (pass == 1 && !is_box) {
                                continue;
                            }
                            if r.contains(ui.mouse) {
                                hit_idx = Some(idx);
                                break;
                            }
                        }
                        if hit_idx.is_some() {
                            break;
                        }
                    }
                    if let Some(idx) = hit_idx {
                        let it = &self.state.perf_settings.layout.items[idx];
                        self.editor_selected_id = Some(it.id.clone());
                        self.editor_dragging = true;
                        self.editor_dragging_all = false;
                        self.editor_drag_start = ui.mouse;
                        self.editor_drag_orig = (it.x, it.y);
                    } else {
                        // Clicking empty space drags the whole overlay!
                        self.editor_dragging = true;
                        self.editor_dragging_all = true;
                        self.editor_drag_start = ui.mouse;
                        self.editor_drag_orig = (
                            self.state.perf_settings.layout.offset_x,
                            self.state.perf_settings.layout.offset_y,
                        );
                    }
                }
            }
        }

        // Active corner-resize drag (scales the ENTIRE overlay proportionally like resizing a Windows window!)
        if let Some(corner) = self.editor_resize_corner {
            if ui.mouse_down {
                let (ax, ay) = self.editor_resize_anchor;
                let mx = ((ui.mouse.x - canvas_r.x) / px_per_unit.max(0.01))
                    .clamp(4.0, OverlayLayout::DESIGN_W - 4.0);
                let my = ((ui.mouse.y - canvas_r.y) / px_per_unit.max(0.01))
                    .clamp(4.0, OverlayLayout::DESIGN_H - 4.0);

                let (avail_w_dir, avail_h_dir, want_w, want_h) = match corner {
                    0 => (ax - 4.0, ay - 4.0, (ax - mx).max(16.0), (ay - my).max(12.0)),
                    1 => (
                        OverlayLayout::DESIGN_W - 4.0 - ax,
                        ay - 4.0,
                        (mx - ax).max(16.0),
                        (ay - my).max(12.0),
                    ),
                    2 => (
                        ax - 4.0,
                        OverlayLayout::DESIGN_H - 4.0 - ay,
                        (ax - mx).max(16.0),
                        (my - ay).max(12.0),
                    ),
                    _ => (
                        OverlayLayout::DESIGN_W - 4.0 - ax,
                        OverlayLayout::DESIGN_H - 4.0 - ay,
                        (mx - ax).max(16.0),
                        (my - ay).max(12.0),
                    ),
                };
                let max_sc = (avail_w_dir / raw_w)
                    .min(avail_h_dir / raw_h)
                    .clamp(0.4, 2.2);
                let req_sc = ((want_w / raw_w) * 0.5 + (want_h / raw_h) * 0.5).clamp(0.4, max_sc);
                let new_sc = (req_sc * 100.0).round() / 100.0;
                let new_x0 = match corner {
                    0 | 2 => ax - raw_w * new_sc,
                    _ => ax,
                };
                let new_y0 = match corner {
                    0 | 1 => ay - raw_h * new_sc,
                    _ => ay,
                };
                self.state.perf_settings.layout.scale = new_sc;
                self.state.perf_settings.layout.offset_x = (new_x0 - raw_origin.0).round();
                self.state.perf_settings.layout.offset_y = (new_y0 - raw_origin.1).round();
                self.state.perf_settings.layout.clamp_to_canvas();
                self.editor_unsaved = true;
                live_sync_only = true;
            } else {
                self.editor_resize_corner = None;
                dirty = true;
            }
        } else if self.editor_dragging {
            if ui.mouse_down {
                if self.editor_dragging_all {
                    let dx_units = if canvas_slack_x > 1.0 && max_design_slack_x > 1.0 {
                        (ui.mouse.x - self.editor_drag_start.x) * (max_design_slack_x / canvas_slack_x)
                    } else {
                        (ui.mouse.x - self.editor_drag_start.x) / px_per_unit.max(0.01)
                    };
                    let dy_units = if canvas_slack_y > 1.0 && max_design_slack_y > 1.0 {
                        (ui.mouse.y - self.editor_drag_start.y) * (max_design_slack_y / canvas_slack_y)
                    } else {
                        (ui.mouse.y - self.editor_drag_start.y) / px_per_unit.max(0.01)
                    };
                    self.state.perf_settings.layout.offset_x =
                        ((self.editor_drag_orig.0 + dx_units) / 2.0).round() * 2.0;
                    self.state.perf_settings.layout.offset_y =
                        ((self.editor_drag_orig.1 + dy_units) / 2.0).round() * 2.0;
                    self.state.perf_settings.layout.clamp_to_canvas();
                    self.editor_unsaved = true;
                    live_sync_only = true;
                } else if let Some(sid) = self.editor_selected_id.as_deref() {
                    let sc = self.state.perf_settings.layout.scale.clamp(0.4, 2.2);
                    let off_x = self.state.perf_settings.layout.offset_x;
                    let off_y = self.state.perf_settings.layout.offset_y;
                    let dx_item = (ui.mouse.x - self.editor_drag_start.x) / eff_px.max(0.01);
                    let dy_item = (ui.mouse.y - self.editor_drag_start.y) / eff_px.max(0.01);
                    if let Some(it) = self
                        .state
                        .perf_settings
                        .layout
                        .items
                        .iter_mut()
                        .find(|i| i.id == sid)
                    {
                        let (bw, bh) = it.estimated_bounds();
                        let new_x = ((self.editor_drag_orig.0 + dx_item) / 2.0).round() * 2.0;
                        let new_y = ((self.editor_drag_orig.1 + dy_item) / 2.0).round() * 2.0;
                        // Keep individual element strictly inside the 960x540 editing area!
                        let min_ix = raw_origin.0 + (4.0 - raw_origin.0 - off_x) / sc;
                        let max_ix =
                            raw_origin.0 + (OverlayLayout::DESIGN_W - 4.0 - bw * sc - raw_origin.0 - off_x) / sc;
                        let min_iy = raw_origin.1 + (4.0 - raw_origin.1 - off_y) / sc;
                        let max_iy =
                            raw_origin.1 + (OverlayLayout::DESIGN_H - 4.0 - bh * sc - raw_origin.1 - off_y) / sc;
                        it.x = new_x.clamp(min_ix.min(max_ix), max_ix.max(min_ix)).max(0.0);
                        it.y = new_y.clamp(min_iy.min(max_iy), max_iy.max(min_iy)).max(0.0);
                        self.editor_unsaved = true;
                        live_sync_only = true;
                    }
                    self.state.perf_settings.layout.clamp_to_canvas();
                }
            } else {
                self.editor_dragging = false;
                self.editor_dragging_all = false;
                dirty = true;
            }
        }

        // Draw refined whole-overlay frame + 4 sleek circular corner resize grips
        if let Some(gr) = group_screen_r {
            let frame_col = if self.editor_move_all
                || self.editor_dragging_all
                || self.editor_resize_corner.is_some()
            {
                Color::new(0.063, 0.725, 0.506, 0.85)
            } else {
                Color::new(0.22, 0.74, 0.97, 0.38)
            };
            draw_rectangle_lines(gr.x - 1.0, gr.y - 1.0, gr.w + 2.0, gr.h + 2.0, 1.2, frame_col);

            let corners = [
                (gr.x, gr.y),
                (gr.x + gr.w, gr.y),
                (gr.x, gr.y + gr.h),
                (gr.x + gr.w, gr.y + gr.h),
            ];
            for (ci, (cx, cy)) in corners.iter().enumerate() {
                let hit_r = Rect::new(*cx - 9.0, *cy - 9.0, 18.0, 18.0);
                let active =
                    self.editor_resize_corner == Some(ci as u8) || ui.hovered(hit_r);
                let r_outer = if active { 6.0 } else { 4.8 };
                draw_circle(*cx, *cy, r_outer + 1.2, Theme::TEXT_PRIMARY);
                draw_circle(
                    *cx,
                    *cy,
                    r_outer,
                    if active { Theme::EMERALD } else { Theme::CYAN },
                );
            }

            // Show live scale badge while actively resizing from a corner
            if self.editor_resize_corner.is_some() {
                let badge = format!(
                    "Escala: {:.0}%",
                    self.state.perf_settings.layout.scale * 100.0
                );
                let bx = (gr.x + gr.w + 8.0).min(canvas_r.x + canvas_r.w - 92.0);
                let by = (gr.y + gr.h - 22.0).clamp(canvas_r.y + 4.0, canvas_r.y + canvas_r.h - 26.0);
                draw_pill(
                    fonts,
                    bx,
                    by,
                    &badge,
                    Theme::mix(Theme::BG_APP, Theme::EMERALD, 0.35),
                    Theme::EMERALD,
                    11,
                );
            }
        }

        // Draw cyan highlight on the individually selected element when in item mode
        if !self.editor_move_all && !self.editor_dragging_all && self.editor_resize_corner.is_none() {
            if let Some(sid) = self.editor_selected_id.as_deref() {
                if let Some(&(_, sr)) = item_rects.iter().find(|(idx, _)| {
                    self.state
                        .perf_settings
                        .layout
                        .items
                        .get(*idx)
                        .map(|it| it.id.as_str() == sid)
                        .unwrap_or(false)
                }) {
                    draw_rectangle_lines(
                        sr.x - 2.0,
                        sr.y - 2.0,
                        sr.w + 4.0,
                        sr.h + 4.0,
                        1.8,
                        Theme::CYAN,
                    );
                }
            }
        }

        // Bottom live status strip inside Center Panel
        let strip_r = Rect::new(
            center_r.x + 12.0,
            center_r.y + center_r.h - bottom_strip_h - 8.0,
            center_r.w - 24.0,
            bottom_strip_h,
        );
        draw_card(strip_r, Theme::BG_CARD_ALT, Theme::BORDER);
        let hud_win_cnt = self
            .instances
            .iter()
            .filter(|inst| {
                self.state.perf_settings.overlay_enabled_all
                    || self.perf_overlay_pids.contains(&inst.pid)
                    || self.state.accounts.iter().any(|a| {
                        a.profile.perf_overlay
                            && (self.running_pids.get(&a.id).copied() == Some(inst.pid)
                                || inst
                                    .linked_account
                                    .as_deref()
                                    .map(|u| u.eq_ignore_ascii_case(&a.username))
                                    .unwrap_or(false))
                    })
            })
            .count();
        let all_btn_w = 136.0;
        let all_btn = Rect::new(
            strip_r.x + strip_r.w - all_btn_w - 10.0,
            strip_r.y + 12.0,
            all_btn_w,
            30.0,
        );
        let info_w = (all_btn.x - strip_r.x - 24.0).max(90.0);
        fonts.text(
            &truncate_for_width(
                fonts,
                &format!(
                    "HUD ativo: {}/{} janela(s) • Perfil: {}",
                    hud_win_cnt,
                    self.instances.len(),
                    self.state.perf_settings.active_profile
                ),
                info_w,
                12,
            ),
            strip_r.x + 12.0,
            strip_r.y + 22.0,
            12,
            Theme::TEXT_PRIMARY,
            true,
        );
        fonts.text(
            &truncate_for_width(
                fonts,
                "Alterações salvas automaticamente no perfil ativo e aplicadas ao vivo.",
                info_w,
                11,
            ),
            strip_r.x + 12.0,
            strip_r.y + 40.0,
            11,
            Theme::TEXT_MUTED,
            false,
        );
        if button(
            ui,
            fonts,
            all_btn,
            if self.state.perf_settings.overlay_enabled_all {
                "HUD Global: ON"
            } else {
                "Mostrar em Todas"
            },
            if self.state.perf_settings.overlay_enabled_all {
                Theme::EMERALD
            } else {
                Theme::CYAN
            },
            self.state.perf_settings.overlay_enabled_all,
        ) {
            self.state.perf_settings.overlay_enabled_all =
                !self.state.perf_settings.overlay_enabled_all;
            dirty = true;
        }

        // ==================== RIGHT PANEL: SELECTED ELEMENT PROPERTIES ====================
        draw_card(right_r, Theme::BG_CARD, Theme::BORDER);
        let rx = right_r.x + 12.0;
        let rw = right_r.w - 24.0;
        let mut ry = right_r.y + 20.0;

        fonts.text("PROPRIEDADES DO ELEMENTO", rx, ry, 11, Theme::CYAN, true);
        ry += 12.0;

        let prop_idx = self.editor_selected_id.as_deref().and_then(|sid| {
            self.state
                .perf_settings
                .layout
                .items
                .iter()
                .position(|it| it.id == sid)
        });

        if let Some(idx) = prop_idx {
            let mut prop_delete_clicked = false;
            {
                let it = &mut self.state.perf_settings.layout.items[idx];
                let del_btn_w = 62.0;
                fonts.text(
                    &truncate_for_width(fonts, &it.describe(), (rw - del_btn_w - 8.0).max(60.0), 13),
                    rx,
                    ry + 11.0,
                    13,
                    Theme::TEXT_PRIMARY,
                    true,
                );
                if button(
                    ui,
                    fonts,
                    Rect::new(rx + rw - del_btn_w, ry - 4.0, del_btn_w, 22.0),
                    "Apagar",
                    Theme::ROSE,
                    true,
                ) {
                    prop_delete_clicked = true;
                }
                ry += 22.0;

                if toggle_switch(ui, fonts, rx, ry, rw, "Visível", None, &mut it.visible, Theme::EMERALD) {
                    dirty = true;
                }
                ry += 32.0;

            // Sensor picker for Value / Bar / Graph (click center button for full searchable HyperCore sensor catalog!)
            if matches!(
                it.kind,
                OverlayItemKind::Value | OverlayItemKind::Bar | OverlayItemKind::Graph
            ) {
                fonts.text(
                    "Sensor (clique p/ lista completa):",
                    rx,
                    ry + 11.0,
                    11,
                    Theme::TEXT_MUTED,
                    true,
                );
                ry += 16.0;
                let arr_w = 24.0;
                let mid_w = (rw - arr_w * 2.0 - 8.0).max(80.0);
                if button(ui, fonts, Rect::new(rx, ry, arr_w, 24.0), "<", Theme::CYAN, false) {
                    it.custom_sensor_id = None;
                    it.custom_sensor_name.clear();
                    it.sensor = it.sensor.prev();
                    it.unit = it.sensor.default_unit().to_string();
                    it.max_val = it.sensor.default_max();
                    dirty = true;
                }
                let mid_r = Rect::new(rx + arr_w + 4.0, ry, mid_w, 24.0);
                let cur_sensor_lbl = if it.custom_sensor_id.is_some() && !it.custom_sensor_name.is_empty() {
                    it.custom_sensor_name.as_str()
                } else {
                    it.sensor.label()
                };
                if button(ui, fonts, mid_r, cur_sensor_lbl, Theme::CYAN, false) {
                    self.sensor_picker_open = true;
                    self.sensor_picker_for_editor = true;
                    self.sensor_picker_scroll = 0.0;
                    self.sensor_picker_group_idx = 0;
                    self.sensor_picker_query.clear();
                }
                if button(
                    ui,
                    fonts,
                    Rect::new(mid_r.x + mid_r.w + 4.0, ry, arr_w, 24.0),
                    ">",
                    Theme::CYAN,
                    false,
                ) {
                    it.custom_sensor_id = None;
                    it.custom_sensor_name.clear();
                    it.sensor = it.sensor.next();
                    it.unit = it.sensor.default_unit().to_string();
                    it.max_val = it.sensor.default_max();
                    dirty = true;
                }
                ry += 32.0;
            }

            // Label & Unit inputs
            if it.kind != OverlayItemKind::Box
                && it.kind != OverlayItemKind::Clock
                && it.kind != OverlayItemKind::AccountName
            {
                let half = (rw - 6.0) * 0.5;
                let has_unit = it.kind != OverlayItemKind::Text;
                let lbl_w = if has_unit { half } else { rw };
                fonts.text(
                    if it.kind == OverlayItemKind::Text {
                        "Texto:"
                    } else {
                        "Rótulo:"
                    },
                    rx,
                    ry + 10.0,
                    11,
                    Theme::TEXT_MUTED,
                    true,
                );
                if has_unit {
                    fonts.text("Unidade:", rx + half + 6.0, ry + 10.0, 11, Theme::TEXT_MUTED, true);
                }
                ry += 14.0;
                if text_input(
                    ui,
                    fonts,
                    "ov_item_label",
                    Rect::new(rx, ry, lbl_w, 24.0),
                    "Rótulo",
                    &mut it.label,
                    false,
                    clip,
                ) {
                    it.show_label = !it.label.is_empty();
                    dirty = true;
                }
                if has_unit {
                    if text_input(
                        ui,
                        fonts,
                        "ov_item_unit",
                        Rect::new(rx + half + 6.0, ry, half, 24.0),
                        "Unid.",
                        &mut it.unit,
                        false,
                        clip,
                    ) {
                        it.show_unit = !it.unit.is_empty();
                        dirty = true;
                    }
                }
                ry += 32.0;
            }

            // Font size & Bold for text-bearing items
            if it.kind != OverlayItemKind::Box {
                let mut fsz = it.font_size;
                if slider_f32(
                    ui,
                    fonts,
                    Rect::new(rx, ry, rw, 36.0),
                    "Tamanho da letra",
                    &format!("{:.0}px", fsz),
                    &mut fsz,
                    9.0,
                    32.0,
                    Theme::CYAN,
                ) {
                    it.font_size = fsz.round();
                    dirty = true;
                }
                ry += 40.0;

                if toggle_switch(ui, fonts, rx, ry, rw, "Negrito", None, &mut it.bold, Theme::CYAN) {
                    dirty = true;
                }
                ry += 32.0;

                // Sleek circular color swatches (6x2) inside clean recessed tray
                fonts.text("Cor principal:", rx, ry + 10.0, 11, Theme::TEXT_MUTED, true);
                ry += 15.0;
                draw_rounded_rect(Rect::new(rx, ry, rw, 54.0), 8.0, Theme::BG_INPUT);
                let col_step = (rw - 16.0) / 6.0;
                for (ci, rgb) in PALETTE.iter().enumerate() {
                    let col = ci % 6;
                    let row = ci / 6;
                    let cx = rx + 8.0 + (col as f32 + 0.5) * col_step;
                    let cy = ry + 14.0 + (row as f32) * 26.0;
                    let hit = Rect::new(cx - 11.0, cy - 11.0, 22.0, 22.0);
                    let active = it.color_rgb == *rgb;
                    let hov = ui.hovered(hit);
                    if active || hov {
                        draw_circle(
                            cx,
                            cy,
                            10.5,
                            if active { Theme::TEXT_PRIMARY } else { Theme::CYAN },
                        );
                    }
                    draw_circle(
                        cx,
                        cy,
                        8.5,
                        Color::new(
                            rgb[0] as f32 / 255.0,
                            rgb[1] as f32 / 255.0,
                            rgb[2] as f32 / 255.0,
                            1.0,
                        ),
                    );
                    if hov && ui.clicked {
                        it.color_rgb = *rgb;
                        dirty = true;
                    }
                }
                ry += 62.0;
            }

            // Box/Graph background & border controls
            if matches!(it.kind, OverlayItemKind::Box | OverlayItemKind::Graph) {
                fonts.text("Cor de fundo:", rx, ry + 10.0, 11, Theme::TEXT_MUTED, true);
                ry += 15.0;
                let sw_gap = 4.0;
                let sw_s = (rw - sw_gap * 5.0) / 6.0;
                for (ci, rgb) in BG_PALETTE.iter().enumerate() {
                    let sr = Rect::new(rx + ci as f32 * (sw_s + sw_gap), ry, sw_s, 20.0);
                    let active = it.bg_rgba[0] == rgb[0]
                        && it.bg_rgba[1] == rgb[1]
                        && it.bg_rgba[2] == rgb[2];
                    if active {
                        draw_rounded_rect(
                            Rect::new(sr.x - 2.0, sr.y - 2.0, sr.w + 4.0, sr.h + 4.0),
                            5.0,
                            Theme::CYAN,
                        );
                    }
                    draw_rounded_rect(
                        sr,
                        4.0,
                        Color::new(
                            rgb[0] as f32 / 255.0,
                            rgb[1] as f32 / 255.0,
                            rgb[2] as f32 / 255.0,
                            1.0,
                        ),
                    );
                    if ui.hovered(sr) && ui.clicked {
                        it.bg_rgba = [rgb[0], rgb[1], rgb[2], it.bg_rgba[3].max(195)];
                        dirty = true;
                    }
                }
                ry += 28.0;

                let mut has_bd = it.border_rgb.is_some();
                if toggle_switch(ui, fonts, rx, ry, rw, "Mostrar borda", None, &mut has_bd, Theme::CYAN) {
                    it.border_rgb = if has_bd { Some([56, 189, 248]) } else { None };
                    dirty = true;
                }
                ry += 32.0;
            }

            // Width / Height sliders for Box, Bar, Graph
            if matches!(
                it.kind,
                OverlayItemKind::Box | OverlayItemKind::Bar | OverlayItemKind::Graph
            ) {
                let mut wv = it.width;
                if slider_f32(
                    ui,
                    fonts,
                    Rect::new(rx, ry, rw, 36.0),
                    "Largura",
                    &format!("{:.0}px", wv),
                    &mut wv,
                    60.0,
                    560.0,
                    Theme::INDIGO,
                ) {
                    it.width = wv.round();
                    dirty = true;
                }
                ry += 40.0;

                let (h_lbl, h_min, h_max) = if it.kind == OverlayItemKind::Bar {
                    ("Espessura", 4.0, 22.0)
                } else {
                    ("Altura", 24.0, 360.0)
                };
                let mut hv = it.height;
                if slider_f32(
                    ui,
                    fonts,
                    Rect::new(rx, ry, rw, 36.0),
                    h_lbl,
                    &format!("{:.0}px", hv),
                    &mut hv,
                    h_min,
                    h_max,
                    Theme::INDIGO,
                ) {
                    it.height = hv.round();
                    dirty = true;
                }
                ry += 40.0;
            }

            // Exact fine-tune X / Y position in sleek recessed stepper bar
            if ry + 42.0 <= right_r.y + right_r.h - 4.0 {
                fonts.text(
                    &format!("Posição exata: X {:.0}  Y {:.0}", it.x, it.y),
                    rx,
                    ry + 11.0,
                    11,
                    Theme::TEXT_SECONDARY,
                    false,
                );
                ry += 17.0;
                draw_rounded_rect(Rect::new(rx, ry, rw, 26.0), 7.0, Theme::BG_INPUT);
                let bw4 = (rw - 8.0 - 9.0) / 4.0;
                if soft_button(ui, fonts, Rect::new(rx + 4.0, ry + 3.0, bw4, 20.0), "X-2", Theme::CYAN, false) {
                    it.x = (it.x - 2.0).max(0.0);
                    dirty = true;
                }
                if soft_button(ui, fonts, Rect::new(rx + 4.0 + (bw4 + 3.0), ry + 3.0, bw4, 20.0), "X+2", Theme::CYAN, false) {
                    it.x = (it.x + 2.0).min(OverlayLayout::DESIGN_W - 20.0);
                    dirty = true;
                }
                if soft_button(ui, fonts, Rect::new(rx + 4.0 + (bw4 + 3.0) * 2.0, ry + 3.0, bw4, 20.0), "Y-2", Theme::CYAN, false) {
                    it.y = (it.y - 2.0).max(0.0);
                    dirty = true;
                }
                if soft_button(ui, fonts, Rect::new(rx + 4.0 + (bw4 + 3.0) * 3.0, ry + 3.0, bw4, 20.0), "Y+2", Theme::CYAN, false) {
                    it.y = (it.y + 2.0).min(OverlayLayout::DESIGN_H - 16.0);
                    dirty = true;
                }
            }
            }
            if prop_delete_clicked && idx < self.state.perf_settings.layout.items.len() {
                let removed = self.state.perf_settings.layout.items.remove(idx);
                self.editor_selected_id = self
                    .state
                    .perf_settings
                    .layout
                    .items
                    .last()
                    .map(|it| it.id.clone());
                toast_msg = Some((format!("Elemento '{}' apagado.", removed.describe()), false));
                dirty = true;
            }
        } else {
            fonts.text(
                "Nenhum elemento selecionado",
                rx,
                ry + 10.0,
                13,
                Theme::TEXT_PRIMARY,
                true,
            );
            fonts.text(
                &truncate_for_width(fonts, "Clique num elemento na pré-visualização", rw, 11),
                rx,
                ry + 30.0,
                11,
                Theme::TEXT_MUTED,
                false,
            );
            fonts.text(
                &truncate_for_width(fonts, "ou na lista de Camadas à esquerda", rw, 11),
                rx,
                ry + 46.0,
                11,
                Theme::TEXT_MUTED,
                false,
            );
            fonts.text(
                &truncate_for_width(fonts, "para editar cor, fonte, sensor e posição.", rw, 11),
                rx,
                ry + 62.0,
                11,
                Theme::TEXT_MUTED,
                false,
            );
        }

        if dirty {
            self.state.perf_settings.save_active_profile();
            self.editor_unsaved = false;
            self.save_if_interactive();
            self.sync_perf_monitor(true);
        } else if live_sync_only {
            self.sync_perf_monitor(true);
        }
        if let Some((msg, is_err)) = toast_msg {
            self.notify(&msg, is_err);
        }

        let bottom_y = (left_r.y + left_r.h)
            .max(center_r.y + center_r.h)
            .max(right_r.y + right_r.h);
        bottom_y - area.y
    }

    fn draw_app_settings_tab(
        &mut self,
        ui: &mut UiState,
        fonts: &UiFonts,
        area: Rect,
        clip: Option<&str>,
    ) -> f32 {
        let compact = area.w < 780.0;
        let mut dirty = false;

        // Top Header Card
        let hdr_h = 62.0;
        let hdr_r = Rect::new(area.x, area.y, area.w, hdr_h);
        draw_card(hdr_r, Theme::BG_CARD, Theme::BORDER);

        let ver_badge = format!("v{}", updater::APP_VERSION);
        let ver_w = fonts.measure(&ver_badge, 12, true).width + 20.0;
        draw_pill(
            fonts,
            hdr_r.x + hdr_r.w - ver_w - 16.0,
            hdr_r.y + 18.0,
            &ver_badge,
            Theme::mix(Theme::BG_CARD_ALT, Theme::CYAN, 0.24),
            Theme::CYAN,
            12,
        );
        let hdr_txt_w = (hdr_r.w - ver_w - 48.0).max(120.0);
        fonts.text(
            &truncate_for_width(fonts, "Configurações do Aplicativo", hdr_txt_w, 17),
            hdr_r.x + 18.0,
            hdr_r.y + 26.0,
            17,
            Theme::TEXT_PRIMARY,
            true,
        );
        fonts.text(
            &truncate_for_width(
                fonts,
                "Idioma, inicialização com o Windows, bandeja do sistema e atualizações.",
                hdr_txt_w,
                11,
            ),
            hdr_r.x + 18.0,
            hdr_r.y + 45.0,
            11,
            Theme::TEXT_MUTED,
            false,
        );

        let body_y = hdr_r.y + hdr_h + 14.0;
        let lang_h = 186.0;
        let start_h = 286.0;
        let left_total_h = lang_h + 14.0 + start_h;

        // Build version list: GitHub releases + ensure current v1.0.0 is always listed
        let mut versions: Vec<updater::ReleaseInfo> = self.available_releases.clone();
        let cur_tag = format!("v{}", updater::APP_VERSION);
        if !versions
            .iter()
            .any(|r| r.tag.trim_start_matches(['v', 'V']) == updater::APP_VERSION)
        {
            versions.push(updater::ReleaseInfo {
                tag: cur_tag.clone(),
                name: format!("RbxMulti Manager {}", cur_tag),
                published_at: "Instalada".to_string(),
                download_url: None,
                asset_name: None,
                html_url: format!(
                    "https://github.com/{}/releases",
                    self.state.app_settings.github_repo.trim()
                ),
            });
        }
        let ver_rows_h = 52.0 + (versions.len() as f32) * 52.0;
        let right_needed_h = (272.0 + ver_rows_h).max(left_total_h);

        let (left_x, left_w, right_r) = if compact {
            let rr = Rect::new(area.x, body_y + left_total_h + 14.0, area.w, right_needed_h);
            (area.x, area.w, rr)
        } else {
            let col_w = (area.w - 14.0) * 0.5;
            let rr = Rect::new(area.x + col_w + 14.0, body_y, col_w, right_needed_h);
            (area.x, col_w, rr)
        };

        // ── LEFT CARD 1: Idioma da Interface ──
        let lang_r = Rect::new(left_x, body_y, left_w, lang_h);
        draw_card(lang_r, Theme::BG_CARD, Theme::BORDER);
        let lx = lang_r.x + 16.0;
        let lw = lang_r.w - 32.0;

        fonts.text(
            &truncate_for_width(fonts, "Idioma da Interface", lw, 15),
            lx,
            lang_r.y + 24.0,
            15,
            Theme::TEXT_PRIMARY,
            true,
        );
        fonts.text(
            &truncate_for_width(
                fonts,
                "Escolha o idioma do RbxMulti Manager. A tradução é aplicada na hora.",
                lw,
                11,
            ),
            lx,
            lang_r.y + 42.0,
            11,
            Theme::TEXT_MUTED,
            false,
        );

        let langs = i18n::AppLanguage::all();
        let lgap = 8.0;
        let w3 = (lw - lgap * 2.0) / 3.0;
        for (i, lang) in langs.iter().enumerate() {
            let row = i / 3;
            let col = i % 3;
            let br = Rect::new(
                lx + (col as f32) * (w3 + lgap),
                lang_r.y + 56.0 + (row as f32) * 50.0,
                w3,
                42.0,
            );
            let active = self.state.app_settings.language == *lang;
            if button(
                ui,
                fonts,
                br,
                lang.native_name(),
                if active { Theme::CYAN } else { Theme::TEXT_SECONDARY },
                active,
            ) {
                self.state.app_settings.language = *lang;
                dirty = true;
            }
        }
        if self.state.app_settings.language == i18n::AppLanguage::Auto {
            let det = i18n::detect_system_language().native_name();
            let det_s = format!("Detectado no sistema: {}", det);
            fonts.text(
                &truncate_for_width(fonts, &det_s, lw, 11),
                lx,
                lang_r.y + 174.0,
                11,
                Theme::CYAN,
                true,
            );
        }

        // ── LEFT CARD 2: Inicialização & Bandeja do Sistema ──
        let start_r = Rect::new(left_x, lang_r.y + lang_r.h + 14.0, left_w, start_h);
        draw_card(start_r, Theme::BG_CARD, Theme::BORDER);
        fonts.text(
            &truncate_for_width(fonts, "Inicialização & Bandeja do Sistema", lw, 15),
            lx,
            start_r.y + 24.0,
            15,
            Theme::TEXT_PRIMARY,
            true,
        );
        fonts.text(
            &truncate_for_width(
                fonts,
                "Controle como o RbxMulti Manager inicia junto com o seu computador.",
                lw,
                11,
            ),
            lx,
            start_r.y + 42.0,
            11,
            Theme::TEXT_MUTED,
            false,
        );

        let mut sy = start_r.y + 56.0;
        if Self::draw_profile_toggle_card(
            ui,
            fonts,
            lx,
            sy,
            lw,
            "Iniciar com o Windows",
            "ATIVADO: inicia automaticamente ao ligar o PC (Registro do Windows)",
            "DESATIVADO: o programa só abre quando você clicar no atalho",
            &mut self.state.app_settings.start_with_windows,
            Theme::EMERALD,
        ) {
            dirty = true;
            if !self.is_sandboxed() {
                if let Err(e) = win_engine::set_windows_startup(
                    self.state.app_settings.start_with_windows,
                    self.state.app_settings.start_minimized_to_tray,
                ) {
                    self.notify(&e, true);
                }
            }
        }
        sy += 56.0;

        if Self::draw_profile_toggle_card(
            ui,
            fonts,
            lx,
            sy,
            lw,
            "Iniciar Minimizado na Bandeja do Sistema",
            "ATIVADO: inicia oculto no ícone da bandeja perto do relógio",
            "DESATIVADO: abre a janela principal normalmente ao iniciar",
            &mut self.state.app_settings.start_minimized_to_tray,
            Theme::CYAN,
        ) {
            dirty = true;
            if !self.is_sandboxed() && self.state.app_settings.start_with_windows {
                let _ = win_engine::set_windows_startup(
                    true,
                    self.state.app_settings.start_minimized_to_tray,
                );
            }
        }
        sy += 58.0;

        if button(
            ui,
            fonts,
            Rect::new(lx, sy, lw, 34.0),
            "Minimizar para a Bandeja Agora",
            Theme::INDIGO,
            false,
        ) {
            if !self.is_automated() {
                win_engine::hide_own_window_to_tray();
            }
        }
        sy += 46.0;

        // System info summary box
        let info_r = Rect::new(lx, sy, lw, 54.0);
        draw_card(info_r, Theme::BG_INPUT, Theme::BORDER);
        let is_portable = updater::is_portable_mode();
        fonts.text("Versão Instalada:", info_r.x + 12.0, info_r.y + 21.0, 12, Theme::TEXT_SECONDARY, false);
        fonts.text(&ver_badge, info_r.x + 148.0, info_r.y + 21.0, 12, Theme::CYAN, true);
        fonts.text("Modo de Armazenamento:", info_r.x + 12.0, info_r.y + 41.0, 12, Theme::TEXT_SECONDARY, false);
        fonts.text(
            if is_portable {
                "Portátil (pasta local data\\)"
            } else {
                "Instalado (%APPDATA%)"
            },
            info_r.x + 168.0,
            info_r.y + 41.0,
            12,
            Theme::EMERALD,
            true,
        );

        // ── RIGHT CARD: Atualizações & Seletor de Versão ──
        draw_card(right_r, Theme::BG_CARD, Theme::BORDER);
        let rx = right_r.x + 16.0;
        let rw = right_r.w - 32.0;

        let chk_w = 166.0;
        let chk_lbl = if self.update_checking {
            "Verificando..."
        } else {
            "Verificar Atualizações"
        };
        let chk_r = Rect::new(right_r.x + right_r.w - chk_w - 16.0, right_r.y + 14.0, chk_w, 32.0);
        if button(ui, fonts, chk_r, chk_lbl, Theme::CYAN, !self.update_checking) && !self.update_checking {
            self.trigger_update_check(true);
        }
        let upd_hdr_w = (chk_r.x - rx - 10.0).max(100.0);
        fonts.text(
            &truncate_for_width(fonts, "Atualizações do Aplicativo", upd_hdr_w, 15),
            rx,
            right_r.y + 24.0,
            15,
            Theme::TEXT_PRIMARY,
            true,
        );
        fonts.text(
            &truncate_for_width(
                fonts,
                "Verifique novas versões no GitHub, ative atualizações automáticas ou fixe uma versão.",
                upd_hdr_w,
                11,
            ),
            rx,
            right_r.y + 42.0,
            11,
            Theme::TEXT_MUTED,
            false,
        );

        let mut ry = right_r.y + 58.0;

        // Status banner
        let st_r = Rect::new(rx, ry, rw, 34.0);
        draw_card(st_r, Theme::BG_INPUT, Theme::BORDER);
        fonts.text(
            &truncate_for_width(fonts, &self.update_status_text, st_r.w - 24.0, 12),
            st_r.x + 12.0,
            st_r.y + 21.0,
            12,
            Theme::CYAN,
            true,
        );
        ry += 44.0;

        // Auto-Update toggle (default ON; turning ON clears pinned_version)
        if Self::draw_profile_toggle_card(
            ui,
            fonts,
            rx,
            ry,
            rw,
            "Atualizações Automáticas",
            "ATIVADO: busca e mantém o aplicativo sempre na versão mais recente",
            "DESATIVADO: atualizações automáticas pausadas (ou versão fixa selecionada)",
            &mut self.state.app_settings.auto_update,
            Theme::EMERALD,
        ) {
            if self.state.app_settings.auto_update {
                self.state.app_settings.pinned_version = None;
            }
            dirty = true;
        }
        ry += 58.0;

        // GitHub Repository input
        fonts.text(
            "Repositório GitHub (dono/repo):",
            rx,
            ry + 11.0,
            12,
            Theme::TEXT_SECONDARY,
            true,
        );
        if text_input(
            ui,
            fonts,
            "app_github_repo",
            Rect::new(rx, ry + 18.0, rw, 30.0),
            "TheKillerMRM/RbxMulti-Manager",
            &mut self.input_github_repo,
            false,
            clip,
        ) {
            self.state.app_settings.github_repo = self.input_github_repo.trim().to_string();
            dirty = true;
        }
        ry += 58.0;

        // Version Selector Section
        fonts.text(
            "Versão do Aplicativo (Selecionar Versão)",
            rx,
            ry + 12.0,
            13,
            Theme::TEXT_PRIMARY,
            true,
        );
        fonts.text(
            &truncate_for_width(
                fonts,
                "Escolher uma versão específica desliga automaticamente as atualizações automáticas.",
                rw,
                11,
            ),
            rx,
            ry + 28.0,
            11,
            Theme::TEXT_MUTED,
            false,
        );
        ry += 38.0;

        // Option 0: Latest (Automatic)
        let is_latest_auto =
            self.state.app_settings.pinned_version.is_none() && self.state.app_settings.auto_update;
        let lat_r = Rect::new(rx, ry, rw, 44.0);
        draw_card(
            lat_r,
            if is_latest_auto {
                Theme::mix(Theme::BG_CARD_ALT, Theme::EMERALD, 0.16)
            } else {
                Theme::BG_CARD_ALT
            },
            if is_latest_auto {
                Theme::EMERALD
            } else {
                Theme::BORDER
            },
        );
        let sel_btn_w = 96.0;
        fonts.text(
            &truncate_for_width(fonts, "Mais recente (Automático)", rw - sel_btn_w - 28.0, 13),
            lat_r.x + 12.0,
            lat_r.y + 26.0,
            13,
            if is_latest_auto {
                Theme::EMERALD
            } else {
                Theme::TEXT_PRIMARY
            },
            true,
        );
        if button(
            ui,
            fonts,
            Rect::new(lat_r.x + lat_r.w - sel_btn_w - 10.0, lat_r.y + 8.0, sel_btn_w, 28.0),
            if is_latest_auto { "Ativo" } else { "Escolher" },
            Theme::EMERALD,
            is_latest_auto,
        ) {
            self.state.app_settings.pinned_version = None;
            self.state.app_settings.auto_update = true;
            dirty = true;
        }
        ry += 50.0;

        // Specific version rows
        let mut install_req: Option<updater::ReleaseInfo> = None;
        for rel in versions {
            let vr = Rect::new(rx, ry, rw, 46.0);
            let is_pinned = self
                .state
                .app_settings
                .pinned_version
                .as_deref()
                .map(|p| p.eq_ignore_ascii_case(&rel.tag))
                .unwrap_or(false);
            let is_current = rel.tag.trim_start_matches(['v', 'V']) == updater::APP_VERSION;
            draw_card(
                vr,
                if is_pinned {
                    Theme::mix(Theme::BG_CARD_ALT, Theme::AMBER, 0.16)
                } else {
                    Theme::BG_CARD_ALT
                },
                if is_pinned {
                    Theme::AMBER
                } else {
                    Theme::BORDER
                },
            );

            let dl_w = 108.0;
            let pick_w = 88.0;
            let dl_r = Rect::new(vr.x + vr.w - dl_w - 10.0, vr.y + 9.0, dl_w, 28.0);
            let pick_r = Rect::new(dl_r.x - pick_w - 6.0, vr.y + 9.0, pick_w, 28.0);
            let left_max = (pick_r.x - vr.x - 18.0).max(80.0);

            let title_s = if rel.published_at.is_empty() {
                rel.tag.clone()
            } else {
                format!("{}  •  {}", rel.tag, rel.published_at)
            };
            fonts.text(
                &truncate_for_width(fonts, &title_s, left_max, 13),
                vr.x + 12.0,
                vr.y + 20.0,
                13,
                Theme::TEXT_PRIMARY,
                true,
            );
            let sub_tag = if is_current {
                "Atual"
            } else if is_pinned {
                "Selecionada"
            } else {
                "GitHub Release"
            };
            fonts.text(
                sub_tag,
                vr.x + 12.0,
                vr.y + 36.0,
                11,
                if is_current {
                    Theme::CYAN
                } else if is_pinned {
                    Theme::AMBER
                } else {
                    Theme::TEXT_MUTED
                },
                is_current || is_pinned,
            );

            if button(
                ui,
                fonts,
                pick_r,
                if is_pinned { "Selecionada" } else { "Escolher" },
                if is_pinned { Theme::AMBER } else { Theme::INDIGO },
                is_pinned,
            ) {
                self.state.app_settings.pinned_version = Some(rel.tag.clone());
                // Picking a specific version automatically disables automatic updates
                self.state.app_settings.auto_update = false;
                dirty = true;
            }
            let dl_lbl = if self.update_downloading {
                "Baixando..."
            } else {
                "Baixar / Instalar"
            };
            if button(ui, fonts, dl_r, dl_lbl, Theme::CYAN, false) && !self.update_downloading {
                install_req = Some(rel);
            }
            ry += 52.0;
        }

        if let Some(rel) = install_req {
            self.trigger_release_install(rel);
        }

        if dirty {
            self.save_if_interactive();
        }

        let left_end = start_r.y + start_r.h;
        let right_end = right_r.y + right_r.h;
        left_end.max(right_end) - area.y
    }

    fn draw_sensor_picker_modal(
        &mut self,
        ui: &mut UiState,
        fonts: &UiFonts,
        w: f32,
        h: f32,
        clip: Option<&str>,
    ) {
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.03, 0.06, 0.78));

        let mw = (w - 60.0).min(820.0).max(360.0);
        let mh = (h - 48.0).min(610.0).max(360.0);
        let mr = Rect::new((w - mw) * 0.5, (h - mh) * 0.5, mw, mh);

        if ui.clicked && !ui.hovered(mr) {
            self.sensor_picker_open = false;
            return;
        }

        draw_card(mr, Theme::BG_SIDEBAR, Theme::CYAN);
        let px = mr.x + 18.0;
        let pw = mr.w - 36.0;

        let snap = self.perf_engine.snapshot();
        let total_hw = snap.live_sensors.len();
        let title = if self.sensor_picker_for_editor {
            "Escolher Sensor para o Elemento (Catálogo HyperCore)"
        } else {
            "Todos os Sensores do PC (Catálogo HyperCore + Hardware)"
        };
        fonts.text(
            &truncate_for_width(fonts, title, pw - 42.0, 17),
            px,
            mr.y + 28.0,
            17,
            Theme::TEXT_PRIMARY,
            true,
        );
        let sub = format!(
            "31 sensores rápidos HyperCore + {} sensores de hardware ao vivo ({})",
            total_hw,
            if snap.is_elevated {
                "Modo Admin ativo"
            } else {
                "Sem Admin — CPU° precisa Admin"
            }
        );
        fonts.text(
            &truncate_for_width(fonts, &sub, pw - 42.0, 12),
            px,
            mr.y + 46.0,
            12,
            Theme::TEXT_SECONDARY,
            false,
        );

        let close_r = Rect::new(mr.x + mr.w - 42.0, mr.y + 14.0, 28.0, 28.0);
        if button(ui, fonts, close_r, "X", Theme::ROSE, false) {
            self.sensor_picker_open = false;
            return;
        }

        // Category pills
        const CATS: [&str; 8] = [
            "Todos", "Jogo", "GPU", "VRAM", "CPU", "RAM", "Sistema", "Hardware PC",
        ];
        let mut cy = mr.y + 58.0;
        let c_gap = 5.0;
        let c_w = (pw - c_gap * (CATS.len() as f32 - 1.0)) / CATS.len() as f32;
        for (i, cat) in CATS.iter().enumerate() {
            let r = Rect::new(px + i as f32 * (c_w + c_gap), cy, c_w, 26.0);
            let active = self.sensor_picker_group_idx == i;
            if button(
                ui,
                fonts,
                r,
                cat,
                if active { Theme::CYAN } else { Theme::TEXT_SECONDARY },
                active,
            ) {
                self.sensor_picker_group_idx = i;
                self.sensor_picker_scroll = 0.0;
            }
        }
        cy += 34.0;

        // Search input
        if text_input(
            ui,
            fonts,
            "sensor_picker_search",
            Rect::new(px, cy, pw, 30.0),
            "Procurar sensor (ex.: temperatura, CPU, GPU, ventoinha, VRAM, clock, disco, rede...)",
            &mut self.sensor_picker_query,
            false,
            clip,
        ) {
            self.sensor_picker_scroll = 0.0;
        }
        cy += 38.0;

        // Build filtered list of (group, label, live_val_text, choice)
        enum PickChoice {
            BuiltIn(OverlaySensor),
            Hardware(perf_monitor::LiveHardwareSensor),
        }
        let q = self.sensor_picker_query.trim().to_ascii_lowercase();
        let cat_filter = CATS.get(self.sensor_picker_group_idx).copied().unwrap_or("Todos");
        let fps_hint = if self.state.fps_settings.enabled {
            Some(self.state.fps_settings.target_fps)
        } else {
            Some(60)
        };

        let mut rows: Vec<(String, String, String, PickChoice)> = Vec::new();
        if cat_filter != "Hardware PC" {
            for s in OverlaySensor::all() {
                if cat_filter != "Todos" && s.group() != cat_filter {
                    continue;
                }
                let lbl = s.label();
                if !q.is_empty()
                    && !lbl.to_ascii_lowercase().contains(&q)
                    && !s.group().to_ascii_lowercase().contains(&q)
                {
                    continue;
                }
                let (_, val_s) = perf_monitor::read_sensor_value(s, &snap, 0, fps_hint);
                let disp_val = if val_s == "—" || val_s == "Adm" {
                    val_s
                } else {
                    format!("{} {}", val_s, s.default_unit())
                };
                rows.push((
                    s.group().to_string(),
                    lbl.to_string(),
                    disp_val,
                    PickChoice::BuiltIn(s),
                ));
            }
        }
        if cat_filter == "Todos" || cat_filter == "Hardware PC" {
            for hs in &snap.live_sensors {
                if !q.is_empty()
                    && !hs.name.to_ascii_lowercase().contains(&q)
                    && !hs.group.to_ascii_lowercase().contains(&q)
                    && !hs.kind.to_ascii_lowercase().contains(&q)
                {
                    continue;
                }
                let val_txt = if hs.unit == "V" {
                    format!("{:.3} V", hs.value)
                } else if hs.unit == "GB" {
                    format!("{:.1} GB", hs.value)
                } else {
                    format!("{:.0} {}", hs.value, hs.unit)
                };
                rows.push((
                    hs.group.clone(),
                    format!("{} ({})", hs.name, hs.kind),
                    val_txt,
                    PickChoice::Hardware(hs.clone()),
                ));
            }
        }

        let foot_h = 44.0;
        let list_r = Rect::new(px, cy, pw, (mr.y + mr.h - cy - foot_h - 8.0).max(120.0));
        draw_rounded_rect(list_r, 8.0, Theme::BG_INPUT);

        let cols = if list_r.w >= 540.0 { 2 } else { 1 };
        let row_h = 36.0;
        let total_rows = (rows.len() + cols - 1) / cols;
        let max_scroll = ((total_rows as f32) * (row_h + 6.0) - list_r.h + 12.0).max(0.0);
        if ui.hovered(list_r) && ui.scroll_delta.abs() > 0.001 {
            self.sensor_picker_scroll =
                (self.sensor_picker_scroll - ui.scroll_delta * 56.0).clamp(0.0, max_scroll);
        } else {
            self.sensor_picker_scroll = self.sensor_picker_scroll.min(max_scroll);
        }

        let cell_w = (list_r.w - 16.0 - if cols == 2 { 8.0 } else { 0.0 }) / cols as f32;
        let mut chosen: Option<PickChoice> = None;

        for (idx, (grp, lbl, val_txt, _)) in rows.iter().enumerate() {
            let r_i = idx / cols;
            let c_i = idx % cols;
            let x = list_r.x + 8.0 + c_i as f32 * (cell_w + 8.0);
            let y = list_r.y + 6.0 + r_i as f32 * (row_h + 6.0) - self.sensor_picker_scroll;
            if y + row_h < list_r.y + 2.0 || y > list_r.y + list_r.h - 4.0 {
                continue;
            }
            let cr = Rect::new(x, y, cell_w, row_h);
            let hov = ui.hovered(cr) && ui.hovered(list_r);
            draw_card(
                cr,
                if hov { Theme::mix(Theme::BG_CARD_ALT, Theme::CYAN, 0.22) } else { Theme::BG_CARD },
                if hov { Theme::CYAN } else { Theme::BORDER },
            );

            let val_w = 78.0;
            let txt_w = (cr.w - val_w - 18.0).max(60.0);
            fonts.text(
                &truncate_for_width(fonts, lbl, txt_w, 12),
                cr.x + 10.0,
                cr.y + 15.0,
                12,
                Theme::TEXT_PRIMARY,
                true,
            );
            fonts.text(
                &truncate_for_width(fonts, grp, txt_w, 10),
                cr.x + 10.0,
                cr.y + 29.0,
                10,
                Theme::TEXT_MUTED,
                false,
            );
            let vm = fonts.measure(val_txt, 12, true);
            fonts.text(
                val_txt,
                (cr.x + cr.w - vm.width - 10.0).max(cr.x + txt_w + 10.0),
                cr.y + 22.0,
                12,
                if val_txt == "—" || val_txt == "Adm" {
                    Theme::TEXT_MUTED
                } else {
                    Theme::CYAN
                },
                true,
            );

            if hov && ui.clicked {
                chosen = Some(match &rows[idx].3 {
                    PickChoice::BuiltIn(s) => PickChoice::BuiltIn(*s),
                    PickChoice::Hardware(h) => PickChoice::Hardware(h.clone()),
                });
            }
        }

        if let Some(pick) = chosen {
            let mut dirty = false;
            if self.sensor_picker_for_editor {
                if let Some(sid) = self.editor_selected_id.as_deref() {
                    if let Some(it) = self
                        .state
                        .perf_settings
                        .layout
                        .items
                        .iter_mut()
                        .find(|x| x.id == sid)
                    {
                        match pick {
                            PickChoice::BuiltIn(s) => {
                                it.sensor = s;
                                it.custom_sensor_id = None;
                                it.custom_sensor_name.clear();
                                it.label = s.short_label().to_string();
                                it.show_label = true;
                                it.unit = s.default_unit().to_string();
                                it.show_unit = !it.unit.is_empty();
                                it.max_val = s.default_max();
                            }
                            PickChoice::Hardware(h) => {
                                it.custom_sensor_id = Some(h.id);
                                it.custom_sensor_name = h.name.clone();
                                it.label = h.name.chars().take(16).collect();
                                it.show_label = true;
                                it.unit = h.unit;
                                it.show_unit = !it.unit.is_empty();
                                it.max_val = (h.value * 1.5).max(100.0);
                            }
                        }
                        dirty = true;
                    }
                }
            } else {
                // Opened from Dashboard: add sensor straight onto the overlay & switch to Editor!
                let ts = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis();
                let id = format!("sens-{}", ts % 1_000_000);
                let n = self.state.perf_settings.layout.items.len() as f32;
                let new_item = match pick {
                    PickChoice::BuiltIn(s) => OverlayItem::make_val(
                        &id,
                        s,
                        s.short_label(),
                        s.default_unit(),
                        32.0,
                        42.0 + (n * 18.0) % 180.0,
                        14.0,
                        [56, 189, 248],
                    ),
                    PickChoice::Hardware(h) => OverlayItem {
                        id: id.clone(),
                        kind: OverlayItemKind::Value,
                        visible: true,
                        sensor: OverlaySensor::CpuTemp,
                        custom_sensor_id: Some(h.id),
                        custom_sensor_name: h.name.clone(),
                        x: 32.0,
                        y: 42.0 + (n * 18.0) % 180.0,
                        width: 140.0,
                        height: 22.0,
                        label: h.name.chars().take(14).collect(),
                        show_label: true,
                        unit: h.unit,
                        show_unit: true,
                        font_size: 14.0,
                        bold: true,
                        color_rgb: [56, 189, 248],
                        label_rgb: [148, 163, 184],
                        bg_rgba: [0, 0, 0, 0],
                        border_rgb: None,
                        corner_radius: 6.0,
                        min_val: 0.0,
                        max_val: (h.value * 1.5).max(100.0),
                        warn_above: None,
                        warn_below: None,
                    },
                };
                self.state.perf_settings.layout.items.push(new_item);
                self.editor_selected_id = Some(id);
                self.perf_subtab = PerfSubTab::OverlayEditor;
                dirty = true;
            }
            if dirty {
                self.save_if_interactive();
                self.sync_perf_monitor(true);
            }
            self.sensor_picker_open = false;
            return;
        }

        // Footer
        let fy = mr.y + mr.h - 38.0;
        fonts.text(
            &truncate_for_width(
                fonts,
                if self.sensor_picker_for_editor {
                    "Clique num sensor para atribuir ao elemento selecionado (use a roda do rato para rolar)."
                } else {
                    "Clique em qualquer sensor para adicioná-lo diretamente ao seu Editor de Overlay!"
                },
                pw - 110.0,
                11,
            ),
            px,
            fy + 16.0,
            11,
            Theme::TEXT_MUTED,
            false,
        );
        if button(
            ui,
            fonts,
            Rect::new(mr.x + mr.w - 114.0, fy, 96.0, 28.0),
            "Fechar",
            Theme::CYAN,
            false,
        ) {
            self.sensor_picker_open = false;
        }
        self.hud_items_drawn += 1;
    }
}

fn save_screen_png(path: &PathBuf) -> Result<(u32, u32, usize), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    let img = get_screen_data();
    let w = img.width as u32;
    let h = img.height as u32;
    let bytes = &img.bytes;

    let row_len = (w as usize) * 4;
    let mut flipped = vec![0u8; bytes.len()];
    for y in 0..(h as usize) {
        let src_start = ((h as usize) - 1 - y) * row_len;
        let dst_start = y * row_len;
        flipped[dst_start..dst_start + row_len]
            .copy_from_slice(&bytes[src_start..src_start + row_len]);
    }

    let mut non_bg_pixels = 0usize;
    let first = &flipped[0..4];
    for chunk in flipped.chunks_exact(4).step_by(7) {
        if chunk[0].abs_diff(first[0]) > 12
            || chunk[1].abs_diff(first[1]) > 12
            || chunk[2].abs_diff(first[2]) > 12
        {
            non_bg_pixels += 1;
        }
    }

    let file = File::create(path).map_err(|e| e.to_string())?;
    let writer = BufWriter::new(file);
    let mut encoder = png::Encoder::new(writer, w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut png_writer = encoder.write_header().map_err(|e| e.to_string())?;
    png_writer
        .write_image_data(&flipped)
        .map_err(|e| e.to_string())?;
    Ok((w, h, non_bg_pixels))
}

#[derive(Serialize)]
struct SelfTestStep {
    step: String,
    passed: bool,
    detail: String,
}

#[derive(Serialize)]
struct SelfTestReport {
    version: u32,
    steps: Vec<SelfTestStep>,
}

fn run_self_test_and_write(app: &mut App, path: &PathBuf) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }

    // 1. "move": navigate through all 5 tabs, open/switch login modal modes, and toggle account selection
    let mut visited_tabs = Vec::new();
    for tab in Tab::all() {
        app.active_tab = tab;
        visited_tabs.push(tab.label());
    }
    app.active_tab = Tab::Accounts;
    app.login_modal_open = true;
    app.login_modal_tab = LoginModalTab::OfficialWeb;
    let modal_opened = app.login_modal_open && app.login_modal_tab == LoginModalTab::OfficialWeb;
    app.login_modal_tab = LoginModalTab::ManualCookie;
    let modal_switched = app.login_modal_tab == LoginModalTab::ManualCookie;
    app.login_modal_open = false;

    let before_sel = app.state.accounts.iter().filter(|a| a.selected).count();
    if let Some(first) = app.state.accounts.first_mut() {
        first.selected = !first.selected;
    }
    let after_sel = app.state.accounts.iter().filter(|a| a.selected).count();

    let reorder_ok = if app.state.accounts.len() >= 2 {
        let first_id = app.state.accounts[0].id.clone();
        app.state.accounts.swap(0, 1);
        let swapped = app.state.accounts[1].id == first_id;
        app.state.accounts.swap(0, 1);
        swapped
    } else {
        true
    };

    let i18n_ok = i18n::tr(i18n::AppLanguage::En, "Configurações") == "Settings"
        && i18n::tr(i18n::AppLanguage::Es, "Configurações") == "Ajustes"
        && i18n::tr(i18n::AppLanguage::Zh, "Configurações") == "应用设置"
        && i18n::tr(i18n::AppLanguage::Ja, "Configurações") == "アプリ設定"
        && i18n::language_from_locale_tag("pt-BR") == i18n::AppLanguage::Pt
        && i18n::language_from_locale_tag("pt-PT") == i18n::AppLanguage::Pt
        && i18n::language_from_locale_tag("es-MX") == i18n::AppLanguage::Es
        && i18n::language_from_locale_tag("zh-CN") == i18n::AppLanguage::Zh
        && i18n::language_from_locale_tag("ja-JP") == i18n::AppLanguage::Ja
        && i18n::language_from_locale_tag("fr-FR") == i18n::AppLanguage::En
        && i18n::language_from_locale_tag("de-DE") == i18n::AppLanguage::En
        && app.state.app_settings.auto_update;

    let move_passed = visited_tabs.len() == Tab::all().len()
        && visited_tabs.len() == 7
        && modal_opened
        && modal_switched
        && before_sel != after_sel
        && reorder_ok
        && i18n_ok;

    // 2. "act": add account, enable mutex, set FPS FastFlags, patch XML config, trigger Anti-AFK pulse
    let initial_accounts = app.state.accounts.len();
    app.input_alias = "TesteAuto".to_string();
    app.input_note = "Verificação automática".to_string();
    app.add_account(false);
    let added_ok = app.state.accounts.len() == initial_accounts + 1;

    let mutex_ok = match app.mutex_lock.enable() {
        Ok(_) => app.mutex_lock.is_active() && app.mutex_lock.verify_blocks_roblox_event(),
        Err(_) => {
            // If an external Roblox/old manager already holds ROBLOX_singletonEvent on this host,
            // verify the Mutex-vs-Event collision mechanism directly using a temporary test name.
            win_engine::self_test_mutex_blocks_event()
        }
    };

    app.state.fps_settings.enabled = true;
    app.state.fps_settings.target_fps = 120;
    app.state.roblox_settings.graphics_quality = 2;
    app.state.roblox_settings.disable_shadows = true;
    let ff = roblox_config::build_fastflags_map(
        None,
        &app.state.roblox_settings,
        &app.state.fps_settings,
    );
    let ff_ok = ff.get("DFIntTaskSchedulerTargetFps").and_then(|v| v.as_i64()) == Some(120)
        && ff.get("FIntRenderShadowIntensity").and_then(|v| v.as_i64()) == Some(0);

    let xml = roblox_config::patch_global_basic_settings_xml(
        None,
        &app.state.roblox_settings,
        Some(&app.state.fps_settings),
    );
    let xml_ok = xml.contains("<token name=\"SavedQualityLevel\">2</token>")
        && xml.contains("<int name=\"FramerateCap\">120</int>")
        && xml.contains("<float name=\"MasterVolume\">");

    let pulses_before = app.anti_afk_pulses_total;
    app.trigger_anti_afk(true);
    let afk_ok = app.anti_afk_pulses_total == pulses_before + 1;

    // Verify per-account Eco AFK profile resolution (24 FPS, Vulkan, Quality 1, ultra-low GPU FastFlags, muted XML)
    let eco_ok = if let Some(first) = app.state.accounts.first_mut() {
        first.profile = AccountProfile::eco_afk();
        first.profile.auto_place_id = "104067066727140".to_string();
        first.custom_fps = Some(24);
        let (acc_rbx, acc_fps, ultra_eco, has_ovr) = roblox_config::resolve_account_settings(
            first,
            &app.state.roblox_settings,
            &app.state.fps_settings,
        );
        let eco_ff = roblox_config::build_fastflags_map_ex(None, &acc_rbx, &acc_fps, ultra_eco);
        let eco_xml = roblox_config::patch_global_basic_settings_xml(None, &acc_rbx, Some(&acc_fps));
        let dark_json = roblox_config::patch_app_storage_dark_mode_json(
            Some(r#"{"AuthenticatedTheme":"light","DeviceLevelTheme":"{\"1000002\":\"light\"}"}"#),
            Some(1000002),
            acc_rbx.dark_mode,
            &[],
        );
        // Verify selective XML patch preserves user's in-game volume, sensitivity & graphics when only FPS is overridden,
        // and accurately updates Volume (bars) + Sensitivity (float + FirstPerson/ThirdPerson Vector2) when requested.
        let user_xml = "<roblox version=\"4\"><Item class=\"UserGameSettings\"><Properties><token name=\"SavedQualityLevel\">7</token><int name=\"GraphicsQualityLevel\">7</int><float name=\"MasterVolume\">0.85</float><float name=\"MouseSensitivity\">1.25</float><Vector2 name=\"MouseSensitivityFirstPerson\"><X>1.25</X><Y>1.25</Y></Vector2><Vector2 name=\"MouseSensitivityThirdPerson\"><X>1.25</X><Y>1.25</Y></Vector2><int name=\"FramerateCap\">60</int></Properties></Item></roblox>";
        let selective_fps_xml = roblox_config::patch_xml_selective(
            Some(user_xml),
            &acc_rbx,
            &acc_fps,
            false,
            false,
            false,
            true,
        );
        let mut custom_vol_rbx = acc_rbx.clone();
        custom_vol_rbx.master_volume = 0.4; // 4/10 bars
        custom_vol_rbx.mouse_sensitivity = 1.75;
        let selective_vol_sens_xml = roblox_config::patch_xml_selective(
            Some(user_xml),
            &custom_vol_rbx,
            &acc_fps,
            false,
            true,
            true,
            false,
        );
        let own_game_ok = roblox_api::parse_launch_target(&first.profile.auto_place_id)
            .map(|t| t.place_id == "104067066727140")
            .unwrap_or(false);
        let mut saved_prof = SavedConfigProfile::from_global(
            "test-p".to_string(),
            "Farm Teste".to_string(),
            &acc_rbx,
            &acc_fps,
            Some(24),
        );
        saved_prof.profile.perf_overlay = true;
        let saved_prof_ok = saved_prof.name == "Farm Teste"
            && saved_prof.custom_fps == Some(24)
            && saved_prof.profile.renderer == RendererMode::Vulkan
            && saved_prof.profile.perf_overlay
            && saved_prof.summary().contains("HUD ON");
        let default_prof = AccountProfile::default();
        has_ovr
            && ultra_eco
            && own_game_ok
            && saved_prof_ok
            && acc_rbx.renderer == RendererMode::Vulkan
            && !default_prof.override_graphics
            && !default_prof.override_volume
            && !default_prof.override_sensitivity
            && !default_prof.mute_audio
            && acc_rbx.dark_mode
            && dark_json.contains(r#""AuthenticatedTheme":"dark""#)
            && dark_json.contains(r#""Theme":"dark""#)
            && dark_json.contains(r#"\"1000002\":\"dark\""#)
            && dark_json.contains(r#""DeviceLevelThemeSnapshotTimestamp""#)
            && selective_fps_xml.contains("<token name=\"SavedQualityLevel\">7</token>")
            && selective_fps_xml.contains("<float name=\"MasterVolume\">0.85</float>")
            && selective_fps_xml.contains("<float name=\"MouseSensitivity\">1.25</float>")
            && selective_fps_xml.contains("<int name=\"FramerateCap\">24</int>")
            && selective_vol_sens_xml.contains("<float name=\"MasterVolume\">0.40</float>")
            && selective_vol_sens_xml.contains("<float name=\"MouseSensitivity\">1.75</float>")
            && selective_vol_sens_xml.contains("<X>1.75</X>")
            && selective_vol_sens_xml.contains("<token name=\"SavedQualityLevel\">7</token>")
            && acc_rbx.resolution == ResolutionPreset::Eco480
            && acc_rbx.resolution.dimensions() == Some((480, 320))
            && ResolutionPreset::Tiny360.dimensions() == Some((360, 240))
            && ResolutionPreset::FullHd1080.dimensions() == Some((1920, 1080))
            && eco_ff.get("DFIntTaskSchedulerTargetFps").and_then(|v| v.as_i64()) == Some(24)
            && eco_ff
                .get("FFlagDebugGraphicsPreferVulkan")
                .and_then(|v| v.as_bool())
                == Some(true)
            && eco_ff
                .get("DFFlagDebugRenderForceTechnologyVoxel")
                .and_then(|v| v.as_bool())
                == Some(true)
            && eco_xml.contains("<token name=\"SavedQualityLevel\">1</token>")
            && eco_xml.contains("<float name=\"MasterVolume\">0.00</float>")
    } else {
        false
    };

    let perf_ok = {
        let snap = app.perf_engine.snapshot();
        app.state.perf_settings.show_fps = true;
        app.state.perf_settings.show_gpu_load = true;
        app.state.perf_settings.show_gpu_temp = true;
        app.state.perf_settings.show_cpu_load = true;
        app.state.perf_settings.show_cpu_temp = true;
        app.state.perf_settings.show_ram = true;
        let items_all = perf_monitor::build_overlay_items(&app.state.perf_settings, &snap, 0, Some(60));
        app.state.perf_settings.show_cpu_temp = false;
        let items_5 = perf_monitor::build_overlay_items(&app.state.perf_settings, &snap, 0, Some(60));
        app.state.perf_settings.show_cpu_temp = true;

        // Verify Overlay Editor presets, custom profile cloning/saving, 9-point alignment, canvas clamping & sensor reads
        let mut lay = OverlayLayout::from_preset(OverlayPreset::CompleteGraphs);
        let init_bounds = lay.visible_bounds();
        lay.align_to(1, 1);
        let br_bounds = lay.visible_bounds();
        lay.offset_x = -500.0;
        lay.offset_y = -400.0;
        lay.clamp_to_canvas();
        let clamped_ok = lay
            .visible_bounds()
            .map(|(x0, y0, x1, y1)| {
                x0 >= 0.0 && y0 >= 0.0 && x1 <= OverlayLayout::DESIGN_W && y1 <= OverlayLayout::DESIGN_H
            })
            .unwrap_or(false);
        let cloned_name = app.state.perf_settings.clone_active_profile();
        let profile_ok = !cloned_name.is_empty()
            && app
                .state
                .perf_settings
                .saved_profiles
                .iter()
                .any(|p| p.preset_name == cloned_name && !p.is_builtin);
        let (_, gpu_str) = perf_monitor::read_sensor_value(OverlaySensor::GpuTemp, &snap, 0, Some(60));
        let est_60 = perf_monitor::estimate_pc_load(
            &snap,
            16,
            60,
            1,
            ResolutionPreset::Default,
            false,
            false,
            false,
        );
        let est_ok = est_60.per_inst_cpu_pct < 15.0
            && est_60.per_inst_gpu_pct < 15.0
            && est_60.max_recommended_eco >= est_60.max_recommended_60fps;
        items_all.len() == 6
            && est_ok
            && items_5.len() == 5
            && lay.items.len() >= 10
            && init_bounds.is_some()
            && br_bounds.is_some()
            && init_bounds != br_bounds
            && clamped_ok
            && profile_ok
            && gpu_str == "48"
    };

    let act_passed = added_ok && mutex_ok && ff_ok && xml_ok && afk_ok && eco_ok && perf_ok;

    // 3. "hud": verify HUD elements and rendered pixels
    let img = get_screen_data();
    let mut varied = 0usize;
    if img.bytes.len() >= 4 {
        let base = &img.bytes[0..4];
        for px in img.bytes.chunks_exact(4).step_by(11) {
            if px[0].abs_diff(base[0]) > 10
                || px[1].abs_diff(base[1]) > 10
                || px[2].abs_diff(base[2]) > 10
            {
                varied += 1;
            }
        }
    }
    let hud_passed = app.hud_items_drawn >= 9 && varied > 500;

    let report = SelfTestReport {
        version: 1,
        steps: vec![
            SelfTestStep {
                step: "move".to_string(),
                passed: move_passed,
                detail: format!(
                    "navigated {} tabs, verified login modal modes, and toggled account selection ({} -> {})",
                    visited_tabs.len(),
                    before_sel,
                    after_sel
                ),
            },
            SelfTestStep {
                step: "act".to_string(),
                passed: act_passed,
                detail: format!(
                    "account added={}, mutex active={}, fps+fastflags={}, xml config={}, anti-afk pulse={}",
                    added_ok, mutex_ok, ff_ok, xml_ok, afk_ok
                ),
            },
            SelfTestStep {
                step: "hud".to_string(),
                passed: hud_passed,
                detail: format!(
                    "sidebar tabs, top status bar pills, login modal and cards drawn ({} HUD items, {} non-bg samples)",
                    app.hud_items_drawn, varied
                ),
            },
        ],
    };

    let json = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())
}

fn window_conf() -> Conf {
    let cli = parse_cli_args();
    let automated = cli.screenshot.is_some() || cli.self_test.is_some();
    Conf {
        window_title: "RbxMulti Manager".to_string(),
        window_width: cli.win_w,
        window_height: cli.win_h,
        window_resizable: true,
        high_dpi: false,
        icon: Some(ui::build_window_icon()),
        platform: macroquad::window::miniquad::conf::Platform {
            blocking_event_loop: !automated,
            sleep_interval_ms: Some(1000),
            swap_interval: Some(if automated { 0 } else { 1 }),
            ..Default::default()
        },
        ..Default::default()
    }
}

async fn async_main() {
    let cli = parse_cli_args();
    let mut fonts = UiFonts::load();
    let mut app = App::new(cli);
    fonts.set_language(app.state.app_settings.language);
    if app.active_tab == Tab::AppSettings {
        fonts.ensure_cjk_labels_loaded();
    }

    loop {
        if app.is_automated() && !app.window_lowered {
            win_engine::send_own_window_to_bottom();
            app.window_lowered = true;
        }
        if !app.is_automated()
            && !app.minimized_startup_applied
            && app.frame_count >= 2
            && (app.cli.start_minimized || app.state.app_settings.start_minimized_to_tray)
        {
            app.minimized_startup_applied = true;
            win_engine::hide_own_window_to_tray();
        }
        fonts.poll_async_loads();
        if fonts.lang != app.state.app_settings.language.resolved() {
            fonts.set_language(app.state.app_settings.language);
        }
        if app.active_tab == Tab::AppSettings {
            fonts.ensure_cjk_labels_loaded();
        }

        let dt = get_frame_time() as f64;
        app.update_timers(dt);
        if app.pending_update_exit {
            break;
        }
        if !app.is_automated() {
            app.handle_shortcuts();
        }

        let minimized =
            !app.is_automated() && macroquad::window::miniquad::window::is_window_minimized();
        if !minimized {
            app.draw(&fonts);
        }

        if !app.is_automated() {
            let focused = macroquad::window::miniquad::window::is_window_focused();
            let now = get_time();
            let has_toast = app.toast.as_ref().map(|t| now < t.expires_at).unwrap_or(false);
            let has_highlight = app
                .highlighted_window
                .map(|(_, at)| at.elapsed().as_secs_f32() < 2.9)
                .unwrap_or(false);

            let has_active_afk =
                app.state.anti_afk_settings.enabled && app.has_active_afk_windows();
            let waiting_for_launch = !app.pending_launch_links.is_empty();
            let idle_ms = if minimized {
                if waiting_for_launch || has_active_afk {
                    1000
                } else if app.state.perf_settings.enabled {
                    2000
                } else {
                    3000
                }
            } else if has_toast
                || has_highlight
                || (focused && app.active_input.is_some())
            {
                500
            } else if focused
                && (app.active_tab == Tab::FpsLimiter || app.active_tab == Tab::PerfMonitor)
            {
                900
            } else if waiting_for_launch || has_active_afk {
                1000
            } else if app.state.perf_settings.enabled {
                2000
            } else {
                3000
            };
            macroquad::window::miniquad::window::set_idle_sleep_ms(idle_ms);
        }

        app.frame_count += 1;

        if let Some(path) = app.cli.screenshot.clone() {
            if app.frame_count >= 120 {
                if let Err(e) = save_screen_png(&path) {
                    eprintln!("Screenshot failed: {}", e);
                    std::process::exit(1);
                }
                std::process::exit(0);
            }
        }

        if let Some(path) = app.cli.self_test.clone() {
            match app.frame_count {
                10 => app.active_tab = Tab::MultiInstance,
                20 => app.active_tab = Tab::FpsLimiter,
                30 => app.active_tab = Tab::RobloxConfig,
                40 => app.active_tab = Tab::AntiAfk,
                45 => app.active_tab = Tab::PerfMonitor,
                50 => {
                    app.active_tab = Tab::Accounts;
                    app.login_modal_open = true;
                }
                65 => {
                    if let Err(e) = run_self_test_and_write(&mut app, &path) {
                        eprintln!("Self-test failed: {}", e);
                        std::process::exit(1);
                    }
                    std::process::exit(0);
                }
                _ => {}
            }
        }

        next_frame().await;
    }

    drop(app);
    std::thread::sleep(std::time::Duration::from_millis(200));
    std::process::exit(0);
}

fn main() {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let _ = std::fs::remove_file(dir.join("RbxMultiManager.old.exe"));
        }
    }
    let args: Vec<String> = std::env::args().collect();
    if let Some(pos) = args.iter().position(|a| a == "--web-login") {
        if let Some(out_path) = args.get(pos + 1) {
            let code = web_login::run_web_login_window(std::path::Path::new(out_path));
            std::process::exit(code);
        }
    }
    let skip_auto_elevate = args.iter().any(|a| {
        a == "--screenshot" || a == "--self-test" || a == "--no-elevate" || a == "--demo"
    });
    if !skip_auto_elevate && !perf_monitor::is_elevated() {
        let forwarded: String = args
            .iter()
            .skip(1)
            .map(|a| {
                if a.contains(' ') {
                    format!("\"{}\"", a)
                } else {
                    a.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        if perf_monitor::restart_as_admin_with_args(&forwarded).is_ok() {
            std::process::exit(0);
        }
    }
    macroquad::Window::from_config(window_conf(), async_main());
}
