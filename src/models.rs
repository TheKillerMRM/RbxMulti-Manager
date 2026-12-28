use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Accounts,
    MultiInstance,
    FpsLimiter,
    RobloxConfig,
    AntiAfk,
    PerfMonitor,
    AppSettings,
}

impl Tab {
    pub fn all() -> [Tab; 7] {
        [
            Tab::Accounts,
            Tab::MultiInstance,
            Tab::FpsLimiter,
            Tab::RobloxConfig,
            Tab::AntiAfk,
            Tab::PerfMonitor,
            Tab::AppSettings,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            Tab::Accounts => "Contas & Login",
            Tab::MultiInstance => "Multi-Instância",
            Tab::FpsLimiter => "Limitador FPS",
            Tab::RobloxConfig => "Config Roblox",
            Tab::AntiAfk => "Anti-AFK",
            Tab::PerfMonitor => "Desempenho",
            Tab::AppSettings => "Configurações",
        }
    }

    #[allow(dead_code)]
    pub fn short_badge(&self) -> &'static str {
        match self {
            Tab::Accounts => "1",
            Tab::MultiInstance => "2",
            Tab::FpsLimiter => "3",
            Tab::RobloxConfig => "4",
            Tab::AntiAfk => "5",
            Tab::PerfMonitor => "6",
            Tab::AppSettings => "7",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccountStatus {
    Valid,
    Running,
    Expired,
    Offline,
    Checking,
    Demo,
}

impl AccountStatus {
    pub fn label(&self) -> &'static str {
        match self {
            AccountStatus::Valid => "Válida",
            AccountStatus::Running => "Em Jogo",
            AccountStatus::Expired => "Expirada",
            AccountStatus::Offline => "Sem Cookie",
            AccountStatus::Checking => "Validando...",
            AccountStatus::Demo => "Exemplo",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ResolutionPreset {
    #[default]
    Default,
    Tiny360,
    Eco480,
    Small640,
    Mini800,
    Hd720,
    HdPlus900,
    FullHd1080,
}

impl ResolutionPreset {
    pub fn all() -> [ResolutionPreset; 8] {
        [
            ResolutionPreset::Default,
            ResolutionPreset::Tiny360,
            ResolutionPreset::Eco480,
            ResolutionPreset::Small640,
            ResolutionPreset::Mini800,
            ResolutionPreset::Hd720,
            ResolutionPreset::HdPlus900,
            ResolutionPreset::FullHd1080,
        ]
    }

    pub fn dimensions(&self) -> Option<(i32, i32)> {
        match self {
            ResolutionPreset::Default => None,
            ResolutionPreset::Tiny360 => Some((360, 240)),
            ResolutionPreset::Eco480 => Some((480, 320)),
            ResolutionPreset::Small640 => Some((640, 360)),
            ResolutionPreset::Mini800 => Some((800, 600)),
            ResolutionPreset::Hd720 => Some((1280, 720)),
            ResolutionPreset::HdPlus900 => Some((1600, 900)),
            ResolutionPreset::FullHd1080 => Some((1920, 1080)),
        }
    }

    pub fn short_label(&self, default_name: &'static str) -> &'static str {
        match self {
            ResolutionPreset::Default => default_name,
            ResolutionPreset::Tiny360 => "360x240",
            ResolutionPreset::Eco480 => "480x320",
            ResolutionPreset::Small640 => "640x360",
            ResolutionPreset::Mini800 => "800x600",
            ResolutionPreset::Hd720 => "1280x720",
            ResolutionPreset::HdPlus900 => "1600x900",
            ResolutionPreset::FullHd1080 => "1920x1080",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            ResolutionPreset::Default => "Padrão (Automático)",
            ResolutionPreset::Tiny360 => "360x240 (Ultra AFK)",
            ResolutionPreset::Eco480 => "480x320 (Eco AFK)",
            ResolutionPreset::Small640 => "640x360 (360p Leve)",
            ResolutionPreset::Mini800 => "800x600 (Compacto)",
            ResolutionPreset::Hd720 => "1280x720 (HD 720p)",
            ResolutionPreset::HdPlus900 => "1600x900 (HD+)",
            ResolutionPreset::FullHd1080 => "1920x1080 (Full HD)",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountProfile {
    #[serde(default)]
    pub use_custom: bool,
    #[serde(default)]
    pub override_graphics: bool,
    #[serde(default)]
    pub auto_quality: bool,
    #[serde(default)]
    pub eco_mode: bool,
    #[serde(default = "default_profile_graphics")]
    pub graphics_quality: u8,
    #[serde(default)]
    pub renderer: RendererMode,
    #[serde(default)]
    pub low_cpu_mode: bool,
    #[serde(default)]
    pub low_gpu_mode: bool,
    #[serde(default)]
    pub disable_shadows: bool,
    #[serde(default)]
    pub low_textures: bool,
    #[serde(default)]
    pub disable_post_fx: bool,
    #[serde(default)]
    pub disable_telemetry: bool,
    #[serde(default)]
    pub mute_audio: bool,
    #[serde(default)]
    pub override_volume: bool,
    #[serde(default = "default_profile_volume")]
    pub master_volume: f32,
    #[serde(default)]
    pub override_sensitivity: bool,
    #[serde(default = "default_profile_sensitivity")]
    pub mouse_sensitivity: f32,
    #[serde(default)]
    pub compact_window: bool,
    #[serde(default)]
    pub resolution: ResolutionPreset,
    #[serde(default)]
    pub camera_mode: CameraMode,
    #[serde(default)]
    pub fullscreen: bool,
    #[serde(default = "default_true")]
    pub shift_lock: bool,
    #[serde(default)]
    pub performance_stats: bool,
    #[serde(default)]
    pub override_extras: bool,
    #[serde(default)]
    pub dark_mode: bool,
    #[serde(default)]
    pub perf_overlay: bool,
    #[serde(default)]
    pub auto_place_id: String,
    #[serde(default)]
    pub applied_profile_name: Option<String>,
}

fn default_profile_graphics() -> u8 {
    3
}

fn default_profile_volume() -> f32 {
    0.5
}

fn default_profile_sensitivity() -> f32 {
    1.0
}

impl Default for AccountProfile {
    fn default() -> Self {
        Self {
            use_custom: false,
            override_graphics: false,
            auto_quality: false,
            eco_mode: false,
            graphics_quality: 3,
            renderer: RendererMode::Auto,
            low_cpu_mode: false,
            low_gpu_mode: false,
            disable_shadows: false,
            low_textures: false,
            disable_post_fx: false,
            disable_telemetry: false,
            mute_audio: false,
            override_volume: false,
            master_volume: 0.5,
            override_sensitivity: false,
            mouse_sensitivity: 1.0,
            compact_window: false,
            resolution: ResolutionPreset::Default,
            camera_mode: CameraMode::Default,
            fullscreen: false,
            shift_lock: true,
            performance_stats: false,
            override_extras: false,
            dark_mode: false,
            perf_overlay: false,
            auto_place_id: String::new(),
            applied_profile_name: None,
        }
    }
}

impl AccountProfile {
    /// Ultra-low preset: bare minimum CPU, GPU, FPS, audio, and window pixels so the game
    /// stays alive and responsive to Anti-AFK pulses while consuming minimal PC resources.
    pub fn eco_afk() -> Self {
        Self {
            use_custom: true,
            override_graphics: true,
            auto_quality: false,
            eco_mode: true,
            graphics_quality: 1,
            renderer: RendererMode::Vulkan,
            low_cpu_mode: true,
            low_gpu_mode: true,
            disable_shadows: true,
            low_textures: true,
            disable_post_fx: true,
            disable_telemetry: true,
            mute_audio: true,
            override_volume: true,
            master_volume: 0.0,
            override_sensitivity: false,
            mouse_sensitivity: 1.0,
            compact_window: true,
            resolution: ResolutionPreset::Eco480,
            camera_mode: CameraMode::Default,
            fullscreen: false,
            shift_lock: true,
            performance_stats: false,
            override_extras: false,
            dark_mode: true,
            perf_overlay: false,
            auto_place_id: String::new(),
            applied_profile_name: Some("Eco AFK".to_string()),
        }
    }

    pub fn light_farm() -> Self {
        Self {
            use_custom: true,
            override_graphics: true,
            auto_quality: false,
            eco_mode: false,
            graphics_quality: 2,
            renderer: RendererMode::Vulkan,
            low_cpu_mode: true,
            low_gpu_mode: true,
            disable_shadows: true,
            low_textures: true,
            disable_post_fx: true,
            disable_telemetry: true,
            mute_audio: false,
            override_volume: false,
            master_volume: 0.5,
            override_sensitivity: false,
            mouse_sensitivity: 1.0,
            compact_window: false,
            resolution: ResolutionPreset::Small640,
            camera_mode: CameraMode::Default,
            fullscreen: false,
            shift_lock: true,
            performance_stats: false,
            override_extras: false,
            dark_mode: true,
            perf_overlay: false,
            auto_place_id: String::new(),
            applied_profile_name: Some("Farm Leve".to_string()),
        }
    }

    pub fn effective_resolution(&self, global_res: ResolutionPreset) -> ResolutionPreset {
        if self.resolution != ResolutionPreset::Default {
            self.resolution
        } else if self.compact_window || self.eco_mode {
            ResolutionPreset::Eco480
        } else {
            global_res
        }
    }

    pub fn summary_tag(&self, custom_fps: Option<u32>) -> Option<String> {
        let res_part = if self.resolution != ResolutionPreset::Default {
            format!(" • {}", self.resolution.short_label("Global"))
        } else if self.compact_window || self.eco_mode {
            " • 480x320".to_string()
        } else {
            String::new()
        };
        let game_part = if !self.auto_place_id.trim().is_empty() {
            " • Jogo Direto".to_string()
        } else {
            String::new()
        };
        if self.eco_mode {
            let fps = custom_fps.unwrap_or(24);
            return Some(format!(
                "Eco AFK ({} FPS{} • Gráf {} • {}{})",
                fps,
                res_part,
                self.graphics_quality,
                self.renderer.short_label(),
                game_part
            ));
        }
        if self.use_custom
            || custom_fps.is_some()
            || self.resolution != ResolutionPreset::Default
            || !self.auto_place_id.trim().is_empty()
        {
            let fps_s = match custom_fps {
                Some(f) => format!("{} FPS", f),
                None => "FPS Global".to_string(),
            };
            if self.use_custom || self.resolution != ResolutionPreset::Default {
                return Some(format!(
                    "{}{} • Gráf {} • {}{}",
                    fps_s,
                    res_part,
                    self.graphics_quality,
                    self.renderer.short_label(),
                    game_part
                ));
            }
            return Some(format!("{}{}", fps_s, game_part));
        }
        None
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub user_id: u64,
    pub group: String,
    pub note: String,
    pub cookie_enc: String,
    #[serde(skip)]
    pub cookie_plain: String,
    pub selected: bool,
    pub status: AccountStatus,
    pub custom_fps: Option<u32>,
    pub anti_afk: bool,
    pub last_checked: String,
    #[serde(default)]
    pub is_demo: bool,
    #[serde(default)]
    pub profile: AccountProfile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RendererMode {
    #[default]
    Auto,
    D3D11,
    Vulkan,
    OpenGL,
}

impl RendererMode {
    pub fn label(&self) -> &'static str {
        match self {
            RendererMode::Auto => "Automático",
            RendererMode::D3D11 => "Direct3D 11",
            RendererMode::Vulkan => "Vulkan",
            RendererMode::OpenGL => "OpenGL",
        }
    }

    pub fn short_label(&self) -> &'static str {
        match self {
            RendererMode::Auto => "Auto",
            RendererMode::D3D11 => "D3D11",
            RendererMode::Vulkan => "Vulkan",
            RendererMode::OpenGL => "OpenGL",
        }
    }

    pub fn all() -> [RendererMode; 4] {
        [
            RendererMode::Auto,
            RendererMode::D3D11,
            RendererMode::Vulkan,
            RendererMode::OpenGL,
        ]
    }

    pub fn next(&self) -> Self {
        match self {
            RendererMode::Auto => RendererMode::D3D11,
            RendererMode::D3D11 => RendererMode::Vulkan,
            RendererMode::Vulkan => RendererMode::OpenGL,
            RendererMode::OpenGL => RendererMode::Auto,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CameraMode {
    #[default]
    Default,
    Classic,
    Follow,
    Orbital,
}

impl CameraMode {
    pub fn all() -> [CameraMode; 4] {
        [
            CameraMode::Default,
            CameraMode::Classic,
            CameraMode::Follow,
            CameraMode::Orbital,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            CameraMode::Default => "Padrão",
            CameraMode::Classic => "Clássica",
            CameraMode::Follow => "Seguir",
            CameraMode::Orbital => "Orbital",
        }
    }

    pub fn xml_token(&self) -> u32 {
        match self {
            CameraMode::Default => 0,
            CameraMode::Classic => 1,
            CameraMode::Follow => 2,
            CameraMode::Orbital => 3,
        }
    }

    pub fn from_xml_token(v: u32) -> Self {
        match v {
            1 => CameraMode::Classic,
            2 => CameraMode::Follow,
            3 => CameraMode::Orbital,
            _ => CameraMode::Default,
        }
    }

    pub fn next(&self) -> Self {
        match self {
            CameraMode::Default => CameraMode::Classic,
            CameraMode::Classic => CameraMode::Follow,
            CameraMode::Follow => CameraMode::Orbital,
            CameraMode::Orbital => CameraMode::Default,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AntiAfkMethod {
    SilentWindow,
    FocusPulse,
    Hybrid,
}

impl AntiAfkMethod {
    pub fn label(&self) -> &'static str {
        match self {
            AntiAfkMethod::SilentWindow => "Silencioso (Sem Foco — Experimental)",
            AntiAfkMethod::FocusPulse => "Foco Rápido + Tecla",
            AntiAfkMethod::Hybrid => "Híbrido (Recomendado)",
        }
    }

    pub fn next(&self) -> Self {
        match self {
            AntiAfkMethod::SilentWindow => AntiAfkMethod::Hybrid,
            AntiAfkMethod::Hybrid => AntiAfkMethod::FocusPulse,
            AntiAfkMethod::FocusPulse => AntiAfkMethod::SilentWindow,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AntiAfkKey {
    Space,
    MoveWS,
    RotateArrows,
}

impl AntiAfkKey {
    pub fn label(&self) -> &'static str {
        match self {
            AntiAfkKey::Space => "Espaço (Pular)",
            AntiAfkKey::MoveWS => "W / S (Micro-passo)",
            AntiAfkKey::RotateArrows => "Setas (Girar Câmera)",
        }
    }

    pub fn next(&self) -> Self {
        match self {
            AntiAfkKey::Space => AntiAfkKey::MoveWS,
            AntiAfkKey::MoveWS => AntiAfkKey::RotateArrows,
            AntiAfkKey::RotateArrows => AntiAfkKey::Space,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RobloxSettings {
    pub graphics_quality: u8,
    pub auto_quality: bool,
    pub master_volume: f32,
    pub mouse_sensitivity: f32,
    pub fullscreen: bool,
    pub shift_lock: bool,
    pub performance_stats: bool,
    pub camera_mode: CameraMode,
    pub renderer: RendererMode,
    pub disable_shadows: bool,
    pub low_textures: bool,
    pub disable_post_fx: bool,
    pub disable_telemetry: bool,
    #[serde(default)]
    pub resolution: ResolutionPreset,
    #[serde(default)]
    pub dark_mode: bool,
}

impl Default for RobloxSettings {
    fn default() -> Self {
        Self {
            graphics_quality: 5,
            auto_quality: false,
            master_volume: 0.5,
            mouse_sensitivity: 1.0,
            fullscreen: false,
            shift_lock: true,
            performance_stats: false,
            camera_mode: CameraMode::Default,
            renderer: RendererMode::Auto,
            disable_shadows: false,
            low_textures: false,
            disable_post_fx: false,
            disable_telemetry: false,
            resolution: ResolutionPreset::Default,
            dark_mode: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FpsSettings {
    pub enabled: bool,
    pub target_fps: u32,
    pub unlock_above_240: bool,
    pub low_cpu_background: bool,
}

impl Default for FpsSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            target_fps: 60,
            unlock_above_240: false,
            low_cpu_background: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AntiAfkSettings {
    pub enabled: bool,
    pub interval_minutes: u32,
    pub method: AntiAfkMethod,
    pub action_key: AntiAfkKey,
    pub only_background: bool,
    #[serde(default = "default_true")]
    pub auto_detect_windows: bool,
    #[serde(default = "default_true")]
    pub random_interval: bool,
    #[serde(default = "default_min_interval")]
    pub min_interval_minutes: u32,
    #[serde(default = "default_max_interval")]
    pub max_interval_minutes: u32,
    #[serde(default = "default_true")]
    pub per_window_timers: bool,
    #[serde(default = "default_true")]
    pub humanize_input: bool,
    #[serde(default)]
    pub vary_action: bool,
}

impl Default for AntiAfkSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            interval_minutes: 12,
            method: AntiAfkMethod::Hybrid,
            action_key: AntiAfkKey::Space,
            only_background: true,
            auto_detect_windows: true,
            random_interval: true,
            min_interval_minutes: 4,
            max_interval_minutes: 14,
            per_window_timers: true,
            humanize_input: true,
            vary_action: false,
        }
    }
}

fn default_true() -> bool {
    true
}

fn default_min_interval() -> u32 {
    4
}

fn default_max_interval() -> u32 {
    14
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaunchSettings {
    #[serde(default = "default_true")]
    pub launch_to_home: bool,
    pub place_id_or_url: String,
    pub job_id: String,
    pub stagger_delay_sec: f32,
    pub auto_enable_mutex: bool,
}

impl Default for LaunchSettings {
    fn default() -> Self {
        Self {
            launch_to_home: true,
            place_id_or_url: String::new(),
            job_id: String::new(),
            stagger_delay_sec: 3.0,
            auto_enable_mutex: true,
        }
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct RunningInstance {
    pub pid: u32,
    pub hwnd: isize,
    pub title: String,
    pub exe_path: String,
    pub linked_account: Option<String>,
    pub low_priority: bool,
}

#[derive(Debug, Clone)]
pub struct RobloxInstall {
    pub version_name: String,
    pub exe_path: String,
    pub dir_path: String,
}

#[derive(Debug, Clone)]
pub struct LogEntry {
    pub timestamp: String,
    pub category: String,
    pub message: String,
    pub is_error: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum OverlayCorner {
    #[default]
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl OverlayCorner {
    pub fn label(&self) -> &'static str {
        match self {
            OverlayCorner::TopLeft => "Topo Esq.",
            OverlayCorner::TopRight => "Topo Dir.",
            OverlayCorner::BottomLeft => "Inf. Esq.",
            OverlayCorner::BottomRight => "Inf. Dir.",
        }
    }

    pub fn next(&self) -> Self {
        match self {
            OverlayCorner::TopLeft => OverlayCorner::TopRight,
            OverlayCorner::TopRight => OverlayCorner::BottomRight,
            OverlayCorner::BottomRight => OverlayCorner::BottomLeft,
            OverlayCorner::BottomLeft => OverlayCorner::TopLeft,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum OverlayItemKind {
    #[default]
    Value,
    Bar,
    Graph,
    Box,
    Text,
    Clock,
    AccountName,
}

impl OverlayItemKind {
    pub fn label(&self) -> &'static str {
        match self {
            OverlayItemKind::Value => "Valor",
            OverlayItemKind::Bar => "Barra",
            OverlayItemKind::Graph => "Gráfico",
            OverlayItemKind::Box => "Caixa",
            OverlayItemKind::Text => "Texto",
            OverlayItemKind::Clock => "Relógio",
            OverlayItemKind::AccountName => "Conta",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum OverlaySensor {
    #[default]
    Fps,
    Low1Fps,
    Frametime,
    // GPU
    GpuLoad,
    GpuTemp,
    GpuHotspot,
    GpuClock,
    GpuMemClock,
    GpuPower,
    GpuVoltage,
    GpuFanPct,
    GpuFanRpm,
    // VRAM
    VramUsedGb,
    VramPct,
    VramTemp,
    // CPU
    CpuLoad,
    CpuMaxCore,
    CpuTemp,
    CpuClockAvg,
    CpuClockMax,
    CpuPower,
    CpuVoltage,
    // RAM
    RamUsedGb,
    RamPct,
    RobloxRamMb,
    // System / Storage / Motherboard / Network
    DiskLoad,
    DiskTemp,
    MoboTemp,
    DpcLatency,
    NetDownMbps,
    NetUpMbps,
}

impl OverlaySensor {
    pub fn all() -> [OverlaySensor; 31] {
        [
            OverlaySensor::Fps,
            OverlaySensor::Low1Fps,
            OverlaySensor::Frametime,
            OverlaySensor::GpuLoad,
            OverlaySensor::GpuTemp,
            OverlaySensor::GpuHotspot,
            OverlaySensor::GpuClock,
            OverlaySensor::GpuMemClock,
            OverlaySensor::GpuPower,
            OverlaySensor::GpuVoltage,
            OverlaySensor::GpuFanPct,
            OverlaySensor::GpuFanRpm,
            OverlaySensor::VramUsedGb,
            OverlaySensor::VramPct,
            OverlaySensor::VramTemp,
            OverlaySensor::CpuLoad,
            OverlaySensor::CpuMaxCore,
            OverlaySensor::CpuTemp,
            OverlaySensor::CpuClockAvg,
            OverlaySensor::CpuClockMax,
            OverlaySensor::CpuPower,
            OverlaySensor::CpuVoltage,
            OverlaySensor::RamUsedGb,
            OverlaySensor::RamPct,
            OverlaySensor::RobloxRamMb,
            OverlaySensor::DiskLoad,
            OverlaySensor::DiskTemp,
            OverlaySensor::MoboTemp,
            OverlaySensor::DpcLatency,
            OverlaySensor::NetDownMbps,
            OverlaySensor::NetUpMbps,
        ]
    }

    pub fn group(&self) -> &'static str {
        match self {
            OverlaySensor::Fps | OverlaySensor::Low1Fps | OverlaySensor::Frametime => "Jogo",
            OverlaySensor::GpuLoad
            | OverlaySensor::GpuTemp
            | OverlaySensor::GpuHotspot
            | OverlaySensor::GpuClock
            | OverlaySensor::GpuMemClock
            | OverlaySensor::GpuPower
            | OverlaySensor::GpuVoltage
            | OverlaySensor::GpuFanPct
            | OverlaySensor::GpuFanRpm => "GPU",
            OverlaySensor::VramUsedGb | OverlaySensor::VramPct | OverlaySensor::VramTemp => "VRAM",
            OverlaySensor::CpuLoad
            | OverlaySensor::CpuMaxCore
            | OverlaySensor::CpuTemp
            | OverlaySensor::CpuClockAvg
            | OverlaySensor::CpuClockMax
            | OverlaySensor::CpuPower
            | OverlaySensor::CpuVoltage => "CPU",
            OverlaySensor::RamUsedGb | OverlaySensor::RamPct | OverlaySensor::RobloxRamMb => "RAM",
            OverlaySensor::DiskLoad
            | OverlaySensor::DiskTemp
            | OverlaySensor::MoboTemp
            | OverlaySensor::DpcLatency
            | OverlaySensor::NetDownMbps
            | OverlaySensor::NetUpMbps => "Sistema",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            OverlaySensor::Fps => "FPS (Jogo)",
            OverlaySensor::Low1Fps => "1% Low FPS",
            OverlaySensor::Frametime => "Frametime (ms)",
            OverlaySensor::GpuLoad => "Uso GPU (%)",
            OverlaySensor::GpuTemp => "Temp GPU (°C)",
            OverlaySensor::GpuHotspot => "Hotspot GPU (°C)",
            OverlaySensor::GpuClock => "Clock Núcleo GPU (MHz)",
            OverlaySensor::GpuMemClock => "Clock Memória GPU (MHz)",
            OverlaySensor::GpuPower => "Consumo GPU (W)",
            OverlaySensor::GpuVoltage => "Tensão GPU (V)",
            OverlaySensor::GpuFanPct => "Ventoinha GPU (%)",
            OverlaySensor::GpuFanRpm => "Ventoinha GPU (RPM)",
            OverlaySensor::VramUsedGb => "VRAM Usada (GB)",
            OverlaySensor::VramPct => "Uso VRAM (%)",
            OverlaySensor::VramTemp => "Temp VRAM (°C)",
            OverlaySensor::CpuLoad => "Uso Total CPU (%)",
            OverlaySensor::CpuMaxCore => "Núcleo CPU +Ocupado (%)",
            OverlaySensor::CpuTemp => "Temp CPU (°C)",
            OverlaySensor::CpuClockAvg => "Clock Médio CPU (MHz)",
            OverlaySensor::CpuClockMax => "Clock Máximo CPU (MHz)",
            OverlaySensor::CpuPower => "Consumo CPU (W)",
            OverlaySensor::CpuVoltage => "Tensão CPU (V)",
            OverlaySensor::RamUsedGb => "RAM Sistema (GB)",
            OverlaySensor::RamPct => "Uso RAM (%)",
            OverlaySensor::RobloxRamMb => "RAM Conta (MB)",
            OverlaySensor::DiskLoad => "Disco Ocupado (%)",
            OverlaySensor::DiskTemp => "Temp SSD/Disco (°C)",
            OverlaySensor::MoboTemp => "Temp Placa-Mãe (°C)",
            OverlaySensor::DpcLatency => "Latência Drivers DPC (%)",
            OverlaySensor::NetDownMbps => "Rede Download (MB/s)",
            OverlaySensor::NetUpMbps => "Rede Upload (MB/s)",
        }
    }

    pub fn short_label(&self) -> &'static str {
        match self {
            OverlaySensor::Fps => "FPS",
            OverlaySensor::Low1Fps => "1% LOW",
            OverlaySensor::Frametime => "MS",
            OverlaySensor::GpuLoad => "GPU",
            OverlaySensor::GpuTemp => "GPU",
            OverlaySensor::GpuHotspot => "HOT",
            OverlaySensor::GpuClock => "CLK",
            OverlaySensor::GpuMemClock => "MEM",
            OverlaySensor::GpuPower => "GPU",
            OverlaySensor::GpuVoltage => "GPU V",
            OverlaySensor::GpuFanPct | OverlaySensor::GpuFanRpm => "FAN",
            OverlaySensor::VramUsedGb | OverlaySensor::VramPct | OverlaySensor::VramTemp => "VRAM",
            OverlaySensor::CpuLoad | OverlaySensor::CpuTemp | OverlaySensor::CpuPower => "CPU",
            OverlaySensor::CpuMaxCore => "CORE",
            OverlaySensor::CpuClockAvg | OverlaySensor::CpuClockMax => "CPU",
            OverlaySensor::CpuVoltage => "CPU V",
            OverlaySensor::RamUsedGb | OverlaySensor::RamPct => "RAM",
            OverlaySensor::RobloxRamMb => "RBX",
            OverlaySensor::DiskLoad | OverlaySensor::DiskTemp => "SSD",
            OverlaySensor::MoboTemp => "MOBO",
            OverlaySensor::DpcLatency => "DPC",
            OverlaySensor::NetDownMbps => "DL",
            OverlaySensor::NetUpMbps => "UL",
        }
    }

    pub fn default_unit(&self) -> &'static str {
        match self {
            OverlaySensor::Fps | OverlaySensor::Low1Fps => "FPS",
            OverlaySensor::Frametime => "ms",
            OverlaySensor::GpuLoad
            | OverlaySensor::GpuFanPct
            | OverlaySensor::VramPct
            | OverlaySensor::CpuLoad
            | OverlaySensor::CpuMaxCore
            | OverlaySensor::RamPct
            | OverlaySensor::DiskLoad
            | OverlaySensor::DpcLatency => "%",
            OverlaySensor::GpuTemp
            | OverlaySensor::GpuHotspot
            | OverlaySensor::VramTemp
            | OverlaySensor::CpuTemp
            | OverlaySensor::DiskTemp
            | OverlaySensor::MoboTemp => "°C",
            OverlaySensor::GpuClock
            | OverlaySensor::GpuMemClock
            | OverlaySensor::CpuClockAvg
            | OverlaySensor::CpuClockMax => "MHz",
            OverlaySensor::GpuPower | OverlaySensor::CpuPower => "W",
            OverlaySensor::GpuVoltage | OverlaySensor::CpuVoltage => "V",
            OverlaySensor::GpuFanRpm => "RPM",
            OverlaySensor::VramUsedGb | OverlaySensor::RamUsedGb => "GB",
            OverlaySensor::RobloxRamMb => "MB",
            OverlaySensor::NetDownMbps | OverlaySensor::NetUpMbps => "MB/s",
        }
    }

    pub fn default_max(&self) -> f32 {
        match self {
            OverlaySensor::Fps | OverlaySensor::Low1Fps => 144.0,
            OverlaySensor::Frametime => 33.0,
            OverlaySensor::GpuClock | OverlaySensor::GpuMemClock => 3000.0,
            OverlaySensor::CpuClockAvg | OverlaySensor::CpuClockMax => 5500.0,
            OverlaySensor::GpuPower => 250.0,
            OverlaySensor::CpuPower => 150.0,
            OverlaySensor::GpuVoltage | OverlaySensor::CpuVoltage => 1.6,
            OverlaySensor::GpuFanRpm => 3500.0,
            OverlaySensor::VramUsedGb => 16.0,
            OverlaySensor::RamUsedGb => 32.0,
            OverlaySensor::RobloxRamMb => 2048.0,
            OverlaySensor::NetDownMbps | OverlaySensor::NetUpMbps => 100.0,
            _ => 100.0,
        }
    }

    pub fn next(&self) -> Self {
        let all = Self::all();
        let idx = all.iter().position(|s| s == self).unwrap_or(0);
        all[(idx + 1) % all.len()]
    }

    pub fn prev(&self) -> Self {
        let all = Self::all();
        let idx = all.iter().position(|s| s == self).unwrap_or(0);
        all[(idx + all.len() - 1) % all.len()]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlayItem {
    pub id: String,
    #[serde(default)]
    pub kind: OverlayItemKind,
    #[serde(default = "default_true")]
    pub visible: bool,
    #[serde(default)]
    pub sensor: OverlaySensor,
    #[serde(default)]
    pub custom_sensor_id: Option<String>,
    #[serde(default)]
    pub custom_sensor_name: String,
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub y: f32,
    #[serde(default = "default_ov_w")]
    pub width: f32,
    #[serde(default = "default_ov_h")]
    pub height: f32,
    #[serde(default)]
    pub label: String,
    #[serde(default = "default_true")]
    pub show_label: bool,
    #[serde(default)]
    pub unit: String,
    #[serde(default = "default_true")]
    pub show_unit: bool,
    #[serde(default = "default_ov_font")]
    pub font_size: f32,
    #[serde(default = "default_true")]
    pub bold: bool,
    #[serde(default = "default_ov_color")]
    pub color_rgb: [u8; 3],
    #[serde(default = "default_ov_label_color")]
    pub label_rgb: [u8; 3],
    #[serde(default)]
    pub bg_rgba: [u8; 4],
    #[serde(default)]
    pub border_rgb: Option<[u8; 3]>,
    #[serde(default = "default_ov_radius")]
    pub corner_radius: f32,
    #[serde(default)]
    pub min_val: f32,
    #[serde(default = "default_ov_max")]
    pub max_val: f32,
    #[serde(default)]
    pub warn_above: Option<f32>,
    #[serde(default)]
    pub warn_below: Option<f32>,
}

fn default_ov_w() -> f32 {
    200.0
}
fn default_ov_h() -> f32 {
    36.0
}
fn default_ov_font() -> f32 {
    15.0
}
fn default_ov_color() -> [u8; 3] {
    [241, 245, 249]
}
fn default_ov_label_color() -> [u8; 3] {
    [148, 163, 184]
}
fn default_ov_radius() -> f32 {
    8.0
}
fn default_ov_max() -> f32 {
    100.0
}

impl OverlayItem {
    pub fn describe(&self) -> String {
        let what = match self.kind {
            OverlayItemKind::Value | OverlayItemKind::Bar | OverlayItemKind::Graph => {
                if self.custom_sensor_id.is_some() && !self.custom_sensor_name.is_empty() {
                    if !self.label.is_empty() {
                        format!("{} ({})", self.label, self.custom_sensor_name)
                    } else {
                        self.custom_sensor_name.clone()
                    }
                } else if !self.label.is_empty() {
                    format!("{} ({})", self.label, self.sensor.short_label())
                } else {
                    self.sensor.label().to_string()
                }
            }
            OverlayItemKind::Box => format!("Fundo ({:.0}x{:.0})", self.width, self.height),
            OverlayItemKind::Text => {
                if self.label.is_empty() {
                    "Texto".to_string()
                } else {
                    self.label.clone()
                }
            }
            OverlayItemKind::Clock => "Hora local".to_string(),
            OverlayItemKind::AccountName => "Conta / Janela".to_string(),
        };
        format!("{} • {}", self.kind.label(), what)
    }

    pub fn estimated_bounds(&self) -> (f32, f32) {
        match self.kind {
            OverlayItemKind::Box => (self.width.max(24.0), self.height.max(20.0)),
            OverlayItemKind::Graph => (self.width.max(80.0), self.height.max(28.0)),
            OverlayItemKind::Bar => (self.width.max(80.0), (self.height + 20.0).max(26.0)),
            OverlayItemKind::Text => {
                let chars = self.label.chars().count().max(4) as f32;
                ((chars * self.font_size * 0.58 + 10.0).max(52.0), self.font_size + 8.0)
            }
            OverlayItemKind::Clock => ((self.font_size * 4.8 + 10.0).max(60.0), self.font_size + 8.0),
            OverlayItemKind::AccountName => {
                ((self.font_size * 8.5 + 12.0).max(110.0), self.font_size + 8.0)
            }
            OverlayItemKind::Value => {
                let lbl_len = if self.show_label && !self.label.is_empty() {
                    self.label.chars().count() as f32 + 1.0
                } else {
                    0.0
                };
                let unit_len = if self.show_unit && !self.unit.is_empty() {
                    self.unit.chars().count() as f32 + 0.5
                } else {
                    0.0
                };
                let est_w = ((lbl_len + 4.2 + unit_len) * self.font_size * 0.56 + 10.0).max(56.0);
                (est_w, self.font_size + 8.0)
            }
        }
    }

    pub fn make_val(
        id: &str,
        sensor: OverlaySensor,
        label: &str,
        unit: &str,
        x: f32,
        y: f32,
        font_size: f32,
        color_rgb: [u8; 3],
    ) -> Self {
        Self {
            id: id.to_string(),
            kind: OverlayItemKind::Value,
            visible: true,
            sensor,
            custom_sensor_id: None,
            custom_sensor_name: String::new(),
            x,
            y,
            width: 110.0,
            height: font_size + 8.0,
            label: label.to_string(),
            show_label: !label.is_empty(),
            unit: unit.to_string(),
            show_unit: !unit.is_empty(),
            font_size,
            bold: true,
            color_rgb,
            label_rgb: [148, 163, 184],
            bg_rgba: [0, 0, 0, 0],
            border_rgb: None,
            corner_radius: 6.0,
            min_val: 0.0,
            max_val: sensor.default_max(),
            warn_above: match sensor {
                OverlaySensor::GpuTemp | OverlaySensor::GpuHotspot => Some(82.0),
                OverlaySensor::CpuTemp => Some(85.0),
                OverlaySensor::RamPct => Some(90.0),
                _ => None,
            },
            warn_below: match sensor {
                OverlaySensor::Fps => Some(30.0),
                _ => None,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayPreset {
    Classic,
    FpsOnly,
    Competitive,
    CompleteGraphs,
    CompactBar,
}

impl OverlayPreset {
    pub fn all() -> [OverlayPreset; 5] {
        [
            OverlayPreset::Classic,
            OverlayPreset::FpsOnly,
            OverlayPreset::Competitive,
            OverlayPreset::CompleteGraphs,
            OverlayPreset::CompactBar,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            OverlayPreset::Classic => "Clássico",
            OverlayPreset::FpsOnly => "Só FPS",
            OverlayPreset::Competitive => "Discreto",
            OverlayPreset::CompleteGraphs => "Completo",
            OverlayPreset::CompactBar => "Barra Topo",
        }
    }
}

/// Design-space logical canvas is 960x540 (16:9). Scales proportionally to any Roblox window!
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlayLayout {
    #[serde(default = "default_preset_name")]
    pub preset_name: String,
    #[serde(default)]
    pub is_builtin: bool,
    #[serde(default = "default_ov_scale")]
    pub scale: f32,
    #[serde(default)]
    pub offset_x: f32,
    #[serde(default)]
    pub offset_y: f32,
    #[serde(default = "default_layout_items")]
    pub items: Vec<OverlayItem>,
}

fn default_preset_name() -> String {
    "Clássico".to_string()
}
fn default_ov_scale() -> f32 {
    1.0
}
fn default_layout_items() -> Vec<OverlayItem> {
    OverlayLayout::from_preset(OverlayPreset::Classic).items
}

impl Default for OverlayLayout {
    fn default() -> Self {
        Self::from_preset(OverlayPreset::Classic)
    }
}

impl OverlayLayout {
    pub const DESIGN_W: f32 = 960.0;
    pub const DESIGN_H: f32 = 540.0;

    pub fn from_preset(preset: OverlayPreset) -> Self {
        let mut items = Vec::new();
        match preset {
            OverlayPreset::FpsOnly => {
                items.push(OverlayItem {
                    id: "box-1".to_string(),
                    kind: OverlayItemKind::Box,
                    visible: true,
                    sensor: OverlaySensor::Fps,
                    custom_sensor_id: None,
                    custom_sensor_name: String::new(),
                    x: 12.0,
                    y: 12.0,
                    width: 112.0,
                    height: 44.0,
                    label: String::new(),
                    show_label: false,
                    unit: String::new(),
                    show_unit: false,
                    font_size: 14.0,
                    bold: false,
                    color_rgb: [241, 245, 249],
                    label_rgb: [148, 163, 184],
                    bg_rgba: [11, 16, 27, 200],
                    border_rgb: Some([39, 53, 79]),
                    corner_radius: 10.0,
                    min_val: 0.0,
                    max_val: 100.0,
                    warn_above: None,
                    warn_below: None,
                });
                items.push(OverlayItem::make_val(
                    "val-fps",
                    OverlaySensor::Fps,
                    "",
                    "FPS",
                    22.0,
                    18.0,
                    24.0,
                    [16, 185, 129],
                ));
            }
            OverlayPreset::Classic => {
                items.push(OverlayItem {
                    id: "box-1".to_string(),
                    kind: OverlayItemKind::Box,
                    visible: true,
                    sensor: OverlaySensor::Fps,
                    custom_sensor_id: None,
                    custom_sensor_name: String::new(),
                    x: 12.0,
                    y: 12.0,
                    width: 278.0,
                    height: 196.0,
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
                });
                items.push(OverlayItem {
                    id: "acc-1".to_string(),
                    kind: OverlayItemKind::AccountName,
                    visible: true,
                    sensor: OverlaySensor::Fps,
                    custom_sensor_id: None,
                    custom_sensor_name: String::new(),
                    x: 24.0,
                    y: 18.0,
                    width: 250.0,
                    height: 18.0,
                    label: String::new(),
                    show_label: false,
                    unit: String::new(),
                    show_unit: false,
                    font_size: 11.0,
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
                });
                items.push(OverlayItem::make_val(
                    "val-fps",
                    OverlaySensor::Fps,
                    "FPS",
                    "",
                    24.0,
                    38.0,
                    22.0,
                    [16, 185, 129],
                ));
                items.push(OverlayItem::make_val(
                    "val-low1",
                    OverlaySensor::Low1Fps,
                    "1%",
                    "",
                    168.0,
                    44.0,
                    14.0,
                    [245, 158, 11],
                ));
                items.push(OverlayItem {
                    id: "grp-ft".to_string(),
                    kind: OverlayItemKind::Graph,
                    visible: true,
                    sensor: OverlaySensor::Frametime,
                    custom_sensor_id: None,
                    custom_sensor_name: String::new(),
                    x: 24.0,
                    y: 74.0,
                    width: 254.0,
                    height: 38.0,
                    label: "Frametime".to_string(),
                    show_label: true,
                    unit: "ms".to_string(),
                    show_unit: true,
                    font_size: 11.0,
                    bold: true,
                    color_rgb: [56, 189, 248],
                    label_rgb: [148, 163, 184],
                    bg_rgba: [22, 32, 51, 185],
                    border_rgb: Some([39, 53, 79]),
                    corner_radius: 6.0,
                    min_val: 0.0,
                    max_val: 35.0,
                    warn_above: Some(25.0),
                    warn_below: None,
                });
                items.push(OverlayItem::make_val(
                    "val-gpu",
                    OverlaySensor::GpuLoad,
                    "GPU",
                    "%",
                    24.0,
                    122.0,
                    14.0,
                    [56, 189, 248],
                ));
                items.push(OverlayItem::make_val(
                    "val-gput",
                    OverlaySensor::GpuTemp,
                    "",
                    "°C",
                    168.0,
                    122.0,
                    14.0,
                    [56, 189, 248],
                ));
                items.push(OverlayItem::make_val(
                    "val-cpu",
                    OverlaySensor::CpuLoad,
                    "CPU",
                    "%",
                    24.0,
                    148.0,
                    14.0,
                    [129, 140, 248],
                ));
                items.push(OverlayItem::make_val(
                    "val-cput",
                    OverlaySensor::CpuTemp,
                    "",
                    "°C",
                    168.0,
                    148.0,
                    14.0,
                    [129, 140, 248],
                ));
                items.push(OverlayItem::make_val(
                    "val-ram",
                    OverlaySensor::RamUsedGb,
                    "RAM",
                    "GB",
                    24.0,
                    174.0,
                    14.0,
                    [245, 158, 11],
                ));
                items.push(OverlayItem::make_val(
                    "val-rampct",
                    OverlaySensor::RamPct,
                    "",
                    "%",
                    168.0,
                    174.0,
                    14.0,
                    [192, 132, 252],
                ));
            }
            OverlayPreset::Competitive => {
                items.push(OverlayItem {
                    id: "box-1".to_string(),
                    kind: OverlayItemKind::Box,
                    visible: true,
                    sensor: OverlaySensor::Fps,
                    custom_sensor_id: None,
                    custom_sensor_name: String::new(),
                    x: 822.0,
                    y: 12.0,
                    width: 124.0,
                    height: 58.0,
                    label: String::new(),
                    show_label: false,
                    unit: String::new(),
                    show_unit: false,
                    font_size: 14.0,
                    bold: false,
                    color_rgb: [241, 245, 249],
                    label_rgb: [148, 163, 184],
                    bg_rgba: [11, 16, 27, 175],
                    border_rgb: Some([39, 53, 79]),
                    corner_radius: 8.0,
                    min_val: 0.0,
                    max_val: 100.0,
                    warn_above: None,
                    warn_below: None,
                });
                items.push(OverlayItem::make_val(
                    "val-fps",
                    OverlaySensor::Fps,
                    "",
                    "FPS",
                    834.0,
                    16.0,
                    20.0,
                    [16, 185, 129],
                ));
                items.push(OverlayItem::make_val(
                    "val-ft",
                    OverlaySensor::Frametime,
                    "",
                    "ms",
                    834.0,
                    44.0,
                    12.0,
                    [148, 163, 184],
                ));
            }
            OverlayPreset::CompleteGraphs => {
                items.push(OverlayItem {
                    id: "box-1".to_string(),
                    kind: OverlayItemKind::Box,
                    visible: true,
                    sensor: OverlaySensor::Fps,
                    custom_sensor_id: None,
                    custom_sensor_name: String::new(),
                    x: 12.0,
                    y: 12.0,
                    width: 266.0,
                    height: 278.0,
                    label: String::new(),
                    show_label: false,
                    unit: String::new(),
                    show_unit: false,
                    font_size: 14.0,
                    bold: false,
                    color_rgb: [241, 245, 249],
                    label_rgb: [148, 163, 184],
                    bg_rgba: [11, 16, 27, 222],
                    border_rgb: Some([56, 189, 248]),
                    corner_radius: 12.0,
                    min_val: 0.0,
                    max_val: 100.0,
                    warn_above: None,
                    warn_below: None,
                });
                items.push(OverlayItem {
                    id: "acc-1".to_string(),
                    kind: OverlayItemKind::AccountName,
                    visible: true,
                    sensor: OverlaySensor::Fps,
                    custom_sensor_id: None,
                    custom_sensor_name: String::new(),
                    x: 24.0,
                    y: 20.0,
                    width: 160.0,
                    height: 18.0,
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
                });
                items.push(OverlayItem {
                    id: "clk-1".to_string(),
                    kind: OverlayItemKind::Clock,
                    visible: true,
                    sensor: OverlaySensor::Fps,
                    custom_sensor_id: None,
                    custom_sensor_name: String::new(),
                    x: 206.0,
                    y: 20.0,
                    width: 60.0,
                    height: 18.0,
                    label: String::new(),
                    show_label: false,
                    unit: String::new(),
                    show_unit: false,
                    font_size: 12.0,
                    bold: false,
                    color_rgb: [148, 163, 184],
                    label_rgb: [148, 163, 184],
                    bg_rgba: [0, 0, 0, 0],
                    border_rgb: None,
                    corner_radius: 4.0,
                    min_val: 0.0,
                    max_val: 100.0,
                    warn_above: None,
                    warn_below: None,
                });
                items.push(OverlayItem::make_val(
                    "val-fps",
                    OverlaySensor::Fps,
                    "FPS",
                    "",
                    24.0,
                    42.0,
                    24.0,
                    [16, 185, 129],
                ));
                items.push(OverlayItem::make_val(
                    "val-low1",
                    OverlaySensor::Low1Fps,
                    "1% Low",
                    "",
                    146.0,
                    48.0,
                    14.0,
                    [245, 158, 11],
                ));
                items.push(OverlayItem {
                    id: "grp-ft".to_string(),
                    kind: OverlayItemKind::Graph,
                    visible: true,
                    sensor: OverlaySensor::Frametime,
                    custom_sensor_id: None,
                    custom_sensor_name: String::new(),
                    x: 24.0,
                    y: 78.0,
                    width: 242.0,
                    height: 44.0,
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
                });
                items.push(OverlayItem {
                    id: "bar-gpu".to_string(),
                    kind: OverlayItemKind::Bar,
                    visible: true,
                    sensor: OverlaySensor::GpuLoad,
                    custom_sensor_id: None,
                    custom_sensor_name: String::new(),
                    x: 24.0,
                    y: 132.0,
                    width: 242.0,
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
                });
                items.push(OverlayItem {
                    id: "bar-cpu".to_string(),
                    kind: OverlayItemKind::Bar,
                    visible: true,
                    sensor: OverlaySensor::CpuLoad,
                    custom_sensor_id: None,
                    custom_sensor_name: String::new(),
                    x: 24.0,
                    y: 168.0,
                    width: 242.0,
                    height: 10.0,
                    label: "CPU".to_string(),
                    show_label: true,
                    unit: "%".to_string(),
                    show_unit: true,
                    font_size: 12.0,
                    bold: true,
                    color_rgb: [129, 140, 248],
                    label_rgb: [148, 163, 184],
                    bg_rgba: [0, 0, 0, 0],
                    border_rgb: None,
                    corner_radius: 5.0,
                    min_val: 0.0,
                    max_val: 100.0,
                    warn_above: None,
                    warn_below: None,
                });
                items.push(OverlayItem {
                    id: "bar-ram".to_string(),
                    kind: OverlayItemKind::Bar,
                    visible: true,
                    sensor: OverlaySensor::RamPct,
                    custom_sensor_id: None,
                    custom_sensor_name: String::new(),
                    x: 24.0,
                    y: 204.0,
                    width: 242.0,
                    height: 10.0,
                    label: "RAM".to_string(),
                    show_label: true,
                    unit: "%".to_string(),
                    show_unit: true,
                    font_size: 12.0,
                    bold: true,
                    color_rgb: [245, 158, 11],
                    label_rgb: [148, 163, 184],
                    bg_rgba: [0, 0, 0, 0],
                    border_rgb: None,
                    corner_radius: 5.0,
                    min_val: 0.0,
                    max_val: 100.0,
                    warn_above: Some(90.0),
                    warn_below: None,
                });
                items.push(OverlayItem::make_val(
                    "val-gput",
                    OverlaySensor::GpuTemp,
                    "GPU",
                    "°C",
                    24.0,
                    242.0,
                    13.0,
                    [56, 189, 248],
                ));
                items.push(OverlayItem::make_val(
                    "val-cput",
                    OverlaySensor::CpuTemp,
                    "CPU",
                    "°C",
                    118.0,
                    242.0,
                    13.0,
                    [129, 140, 248],
                ));
                items.push(OverlayItem::make_val(
                    "val-gpup",
                    OverlaySensor::GpuPower,
                    "",
                    "W",
                    212.0,
                    242.0,
                    13.0,
                    [148, 163, 184],
                ));
                items.push(OverlayItem::make_val(
                    "val-ramgb",
                    OverlaySensor::RamUsedGb,
                    "RAM",
                    "GB",
                    24.0,
                    264.0,
                    13.0,
                    [245, 158, 11],
                ));
                items.push(OverlayItem::make_val(
                    "val-rbxram",
                    OverlaySensor::RobloxRamMb,
                    "Conta",
                    "MB",
                    140.0,
                    264.0,
                    13.0,
                    [192, 132, 252],
                ));
            }
            OverlayPreset::CompactBar => {
                items.push(OverlayItem {
                    id: "box-1".to_string(),
                    kind: OverlayItemKind::Box,
                    visible: true,
                    sensor: OverlaySensor::Fps,
                    custom_sensor_id: None,
                    custom_sensor_name: String::new(),
                    x: 12.0,
                    y: 10.0,
                    width: 472.0,
                    height: 34.0,
                    label: String::new(),
                    show_label: false,
                    unit: String::new(),
                    show_unit: false,
                    font_size: 14.0,
                    bold: false,
                    color_rgb: [241, 245, 249],
                    label_rgb: [148, 163, 184],
                    bg_rgba: [11, 16, 27, 210],
                    border_rgb: Some([39, 53, 79]),
                    corner_radius: 10.0,
                    min_val: 0.0,
                    max_val: 100.0,
                    warn_above: None,
                    warn_below: None,
                });
                items.push(OverlayItem::make_val(
                    "val-fps",
                    OverlaySensor::Fps,
                    "FPS",
                    "",
                    22.0,
                    17.0,
                    13.0,
                    [16, 185, 129],
                ));
                items.push(OverlayItem::make_val(
                    "val-gpu",
                    OverlaySensor::GpuLoad,
                    "GPU",
                    "%",
                    98.0,
                    17.0,
                    13.0,
                    [56, 189, 248],
                ));
                items.push(OverlayItem::make_val(
                    "val-gput",
                    OverlaySensor::GpuTemp,
                    "",
                    "°C",
                    176.0,
                    17.0,
                    13.0,
                    [56, 189, 248],
                ));
                items.push(OverlayItem::make_val(
                    "val-cpu",
                    OverlaySensor::CpuLoad,
                    "CPU",
                    "%",
                    236.0,
                    17.0,
                    13.0,
                    [129, 140, 248],
                ));
                items.push(OverlayItem::make_val(
                    "val-cput",
                    OverlaySensor::CpuTemp,
                    "",
                    "°C",
                    316.0,
                    17.0,
                    13.0,
                    [129, 140, 248],
                ));
                items.push(OverlayItem::make_val(
                    "val-ram",
                    OverlaySensor::RamUsedGb,
                    "RAM",
                    "GB",
                    382.0,
                    17.0,
                    13.0,
                    [245, 158, 11],
                ));
            }
        }
        Self {
            preset_name: preset.label().to_string(),
            is_builtin: true,
            scale: 1.0,
            offset_x: 0.0,
            offset_y: 0.0,
            items,
        }
    }

    /// Un-offset, un-scaled bounding box of all visible items in design space.
    pub fn raw_visible_bounds(&self) -> Option<(f32, f32, f32, f32)> {
        let mut min_x = f32::MAX;
        let mut min_y = f32::MAX;
        let mut max_x = f32::MIN;
        let mut max_y = f32::MIN;
        let mut any = false;
        for it in &self.items {
            if !it.visible {
                continue;
            }
            let (w, h) = it.estimated_bounds();
            min_x = min_x.min(it.x);
            min_y = min_y.min(it.y);
            max_x = max_x.max(it.x + w);
            max_y = max_y.max(it.y + h);
            any = true;
        }
        if any {
            Some((min_x, min_y, max_x, max_y))
        } else {
            None
        }
    }

    /// Computes an item's scaled (x, y, w, h) in 960x540 design space, scaling uniformly around
    /// the overlay's group origin so the entire overlay grows/shrinks as one single unit.
    #[allow(dead_code)]
    pub fn item_design_rect(&self, it: &OverlayItem, raw_origin: (f32, f32)) -> (f32, f32, f32, f32) {
        let sc = self.scale.clamp(0.4, 2.2);
        let (bw, bh) = it.estimated_bounds();
        let x = raw_origin.0 + (it.x - raw_origin.0) * sc + self.offset_x;
        let y = raw_origin.1 + (it.y - raw_origin.1) * sc + self.offset_y;
        (x, y, bw * sc, bh * sc)
    }

    /// Computes the scaled + offset bounding box (min_x, min_y, max_x, max_y) of all visible items in 960x540 design space.
    pub fn visible_bounds(&self) -> Option<(f32, f32, f32, f32)> {
        let (rmin_x, rmin_y, rmax_x, rmax_y) = self.raw_visible_bounds()?;
        let sc = self.scale.clamp(0.4, 2.2);
        let w = (rmax_x - rmin_x).max(16.0) * sc;
        let h = (rmax_y - rmin_y).max(16.0) * sc;
        let x0 = rmin_x + self.offset_x;
        let y0 = rmin_y + self.offset_y;
        Some((x0, y0, x0 + w, y0 + h))
    }

    /// Strictly clamps scale and (offset_x, offset_y) so the ENTIRE overlay can NEVER leave the 960x540 editing canvas!
    pub fn clamp_to_canvas(&mut self) {
        let Some((rmin_x, rmin_y, rmax_x, rmax_y)) = self.raw_visible_bounds() else {
            self.offset_x = 0.0;
            self.offset_y = 0.0;
            return;
        };
        let raw_w = (rmax_x - rmin_x).max(16.0);
        let raw_h = (rmax_y - rmin_y).max(16.0);
        let max_scale_w = (Self::DESIGN_W - 8.0) / raw_w;
        let max_scale_h = (Self::DESIGN_H - 8.0) / raw_h;
        let max_scale = max_scale_w.min(max_scale_h).clamp(0.4, 2.2);
        self.scale = self.scale.clamp(0.4, max_scale);

        let scaled_w = raw_w * self.scale;
        let scaled_h = raw_h * self.scale;
        let min_off_x = 4.0 - rmin_x;
        let max_off_x = (Self::DESIGN_W - 4.0 - scaled_w - rmin_x).max(min_off_x);
        let min_off_y = 4.0 - rmin_y;
        let max_off_y = (Self::DESIGN_H - 4.0 - scaled_h - rmin_y).max(min_off_y);

        self.offset_x = self.offset_x.clamp(min_off_x, max_off_x);
        self.offset_y = self.offset_y.clamp(min_off_y, max_off_y);
    }

    /// Snaps the entire overlay group to one of 9 anchor positions (-1/0/+1 horizontally & vertically).
    pub fn align_to(&mut self, horiz: i32, vert: i32) {
        self.clamp_to_canvas();
        let Some((min_x, min_y, max_x, max_y)) = self.visible_bounds() else {
            return;
        };
        let bw = (max_x - min_x).max(20.0);
        let bh = (max_y - min_y).max(20.0);
        let margin = 12.0;
        let target_x = match horiz {
            h if h < 0 => margin,
            h if h > 0 => (Self::DESIGN_W - bw - margin).max(margin),
            _ => (Self::DESIGN_W - bw) * 0.5,
        };
        let target_y = match vert {
            v if v < 0 => margin,
            v if v > 0 => (Self::DESIGN_H - bh - margin).max(margin),
            _ => (Self::DESIGN_H - bh) * 0.5,
        };
        self.offset_x = (self.offset_x + (target_x - min_x)).round();
        self.offset_y = (self.offset_y + (target_y - min_y)).round();
        self.clamp_to_canvas();
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerfMonitorSettings {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub overlay_enabled_all: bool,
    #[serde(default = "default_true")]
    pub show_fps: bool,
    #[serde(default = "default_true")]
    pub show_gpu_load: bool,
    #[serde(default = "default_true")]
    pub show_gpu_temp: bool,
    #[serde(default = "default_true")]
    pub show_cpu_load: bool,
    #[serde(default = "default_true")]
    pub show_cpu_temp: bool,
    #[serde(default = "default_true")]
    pub show_ram: bool,
    #[serde(default)]
    pub corner: OverlayCorner,
    #[serde(default = "default_overlay_opacity")]
    pub opacity: u8,
    #[serde(default)]
    pub layout: OverlayLayout,
    #[serde(default = "default_saved_profiles")]
    pub saved_profiles: Vec<OverlayLayout>,
    #[serde(default = "default_preset_name")]
    pub active_profile: String,
}

fn default_overlay_opacity() -> u8 {
    225
}

fn default_saved_profiles() -> Vec<OverlayLayout> {
    OverlayPreset::all()
        .iter()
        .map(|p| OverlayLayout::from_preset(*p))
        .collect()
}

impl PerfMonitorSettings {
    pub fn ensure_profiles_seeded(&mut self) {
        if self.saved_profiles.is_empty() {
            self.saved_profiles = default_saved_profiles();
        } else {
            // Make sure all 5 built-in presets exist so users can always clone any standard
            for preset in OverlayPreset::all() {
                let lbl = preset.label();
                if !self
                    .saved_profiles
                    .iter()
                    .any(|p| p.preset_name.eq_ignore_ascii_case(lbl))
                {
                    self.saved_profiles.push(OverlayLayout::from_preset(preset));
                }
            }
        }
        if self.active_profile.trim().is_empty() {
            self.active_profile = self.layout.preset_name.clone();
        }
        if !self
            .saved_profiles
            .iter()
            .any(|p| p.preset_name == self.active_profile)
        {
            self.active_profile = self
                .saved_profiles
                .first()
                .map(|p| p.preset_name.clone())
                .unwrap_or_else(|| "Clássico".to_string());
        }
    }

    pub fn unique_profile_name(&self, base: &str) -> String {
        let trimmed = base.trim();
        let clean = if trimmed.is_empty() { "Meu Perfil" } else { trimmed };
        if !self
            .saved_profiles
            .iter()
            .any(|p| p.preset_name.eq_ignore_ascii_case(clean))
        {
            return clean.to_string();
        }
        for i in 2..99 {
            let cand = format!("{} ({})", clean, i);
            if !self
                .saved_profiles
                .iter()
                .any(|p| p.preset_name.eq_ignore_ascii_case(&cand))
            {
                return cand;
            }
        }
        format!("{} (Cópia)", clean)
    }

    /// Saves the current working `layout` into the active saved profile.
    pub fn save_active_profile(&mut self) {
        self.ensure_profiles_seeded();
        self.layout.clamp_to_canvas();
        if let Some(existing) = self
            .saved_profiles
            .iter_mut()
            .find(|p| p.preset_name == self.active_profile)
        {
            let keep_builtin = existing.is_builtin;
            let keep_name = existing.preset_name.clone();
            *existing = self.layout.clone();
            existing.preset_name = keep_name;
            existing.is_builtin = keep_builtin;
            self.layout.preset_name = existing.preset_name.clone();
            self.layout.is_builtin = keep_builtin;
        } else {
            let mut copy = self.layout.clone();
            copy.is_builtin = false;
            self.active_profile = copy.preset_name.clone();
            self.saved_profiles.push(copy);
        }
    }

    /// Clones the currently active overlay (standard or custom) into a new editable custom profile!
    pub fn clone_active_profile(&mut self) -> String {
        self.ensure_profiles_seeded();
        self.layout.clamp_to_canvas();
        let base = format!("{} (Meu)", self.layout.preset_name);
        let new_name = self.unique_profile_name(&base);
        let mut cloned = self.layout.clone();
        cloned.preset_name = new_name.clone();
        cloned.is_builtin = false;
        self.saved_profiles.push(cloned.clone());
        self.active_profile = new_name.clone();
        self.layout = cloned;
        new_name
    }

    /// Creates a clean new minimal custom profile ready to build from scratch.
    pub fn create_new_profile(&mut self) -> String {
        self.ensure_profiles_seeded();
        let new_name = self.unique_profile_name("Meu Overlay");
        let mut fresh = OverlayLayout::from_preset(OverlayPreset::FpsOnly);
        fresh.preset_name = new_name.clone();
        fresh.is_builtin = false;
        self.saved_profiles.push(fresh.clone());
        self.active_profile = new_name.clone();
        self.layout = fresh;
        new_name
    }

    /// Switches to profile by name (preserving current custom profile edits first if active is custom).
    pub fn select_profile(&mut self, name: &str) {
        self.ensure_profiles_seeded();
        if let Some(target) = self
            .saved_profiles
            .iter()
            .find(|p| p.preset_name == name)
            .cloned()
        {
            self.active_profile = target.preset_name.clone();
            self.layout = target;
            self.layout.clamp_to_canvas();
        }
    }

    pub fn rename_active_profile(&mut self, new_raw: &str) -> Result<String, String> {
        self.ensure_profiles_seeded();
        let new_name = new_raw.trim();
        if new_name.is_empty() {
            return Err("Digite um nome válido para o perfil.".to_string());
        }
        if let Some(idx) = self
            .saved_profiles
            .iter()
            .position(|p| p.preset_name == self.active_profile)
        {
            if self.saved_profiles[idx].is_builtin {
                return Err("Perfis padrão não podem ser renomeados — clique em 'Clonar' primeiro!".to_string());
            }
            if self.saved_profiles.iter().enumerate().any(|(i, p)| {
                i != idx && p.preset_name.eq_ignore_ascii_case(new_name)
            }) {
                return Err("Já existe um perfil com esse nome.".to_string());
            }
            self.saved_profiles[idx].preset_name = new_name.to_string();
            self.active_profile = new_name.to_string();
            self.layout.preset_name = new_name.to_string();
            return Ok(new_name.to_string());
        }
        Err("Perfil ativo não encontrado.".to_string())
    }

    /// Deletes a custom profile, or resets a built-in standard preset back to factory layout.
    pub fn delete_or_reset_active_profile(&mut self) -> String {
        self.ensure_profiles_seeded();
        if let Some(idx) = self
            .saved_profiles
            .iter()
            .position(|p| p.preset_name == self.active_profile)
        {
            if self.saved_profiles[idx].is_builtin {
                let lbl = self.saved_profiles[idx].preset_name.clone();
                let preset = OverlayPreset::all()
                    .into_iter()
                    .find(|p| p.label() == lbl)
                    .unwrap_or(OverlayPreset::Classic);
                let restored = OverlayLayout::from_preset(preset);
                self.saved_profiles[idx] = restored.clone();
                self.layout = restored;
                return format!("Padrão '{}' restaurado ao original.", lbl);
            } else {
                let removed = self.saved_profiles.remove(idx);
                let next_name = self
                    .saved_profiles
                    .first()
                    .map(|p| p.preset_name.clone())
                    .unwrap_or_else(|| "Clássico".to_string());
                self.select_profile(&next_name);
                return format!("Perfil personalizado '{}' removido.", removed.preset_name);
            }
        }
        "Nenhum perfil alterado.".to_string()
    }
}

impl Default for PerfMonitorSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            overlay_enabled_all: false,
            show_fps: true,
            show_gpu_load: true,
            show_gpu_temp: true,
            show_cpu_load: true,
            show_cpu_temp: true,
            show_ram: true,
            corner: OverlayCorner::TopLeft,
            opacity: 225,
            layout: OverlayLayout::default(),
            saved_profiles: default_saved_profiles(),
            active_profile: "Clássico".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedConfigProfile {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub custom_fps: Option<u32>,
    #[serde(default = "default_true")]
    pub anti_afk: bool,
    #[serde(default)]
    pub profile: AccountProfile,
}

impl SavedConfigProfile {
    pub fn from_global(
        id: String,
        name: String,
        rbx: &RobloxSettings,
        fps: &FpsSettings,
        override_fps: Option<u32>,
    ) -> Self {
        let target_fps = override_fps.or(if fps.enabled {
            Some(fps.target_fps.clamp(5, 999))
        } else {
            None
        });
        let vol_zero = rbx.master_volume <= 0.01;
        let is_low_gpu = rbx.disable_shadows && rbx.low_textures && rbx.disable_post_fx;
        let compact = matches!(
            rbx.resolution,
            ResolutionPreset::Tiny360 | ResolutionPreset::Eco480
        );
        Self {
            id,
            name: name.clone(),
            custom_fps: target_fps,
            anti_afk: true,
            profile: AccountProfile {
                use_custom: true,
                override_graphics: true,
                auto_quality: rbx.auto_quality,
                eco_mode: false,
                graphics_quality: rbx.graphics_quality.clamp(1, 10),
                renderer: rbx.renderer,
                low_cpu_mode: fps.low_cpu_background,
                low_gpu_mode: is_low_gpu,
                disable_shadows: rbx.disable_shadows,
                low_textures: rbx.low_textures,
                disable_post_fx: rbx.disable_post_fx,
                disable_telemetry: rbx.disable_telemetry,
                mute_audio: vol_zero,
                override_volume: true,
                master_volume: rbx.master_volume.clamp(0.0, 1.0),
                override_sensitivity: true,
                mouse_sensitivity: rbx.mouse_sensitivity.clamp(0.1, 4.0),
                compact_window: compact,
                resolution: rbx.resolution,
                camera_mode: rbx.camera_mode,
                fullscreen: rbx.fullscreen,
                shift_lock: rbx.shift_lock,
                performance_stats: rbx.performance_stats,
                override_extras: true,
                dark_mode: rbx.dark_mode,
                perf_overlay: false,
                auto_place_id: String::new(),
                applied_profile_name: Some(name),
            },
        }
    }

    pub fn summary(&self) -> String {
        let fps_s = match self.custom_fps {
            Some(f) => format!("{} FPS", f),
            None => "FPS Global".to_string(),
        };
        let res_s = if self.profile.fullscreen && self.profile.resolution == ResolutionPreset::Default {
            "Tela Cheia"
        } else {
            self.profile.resolution.short_label("Global")
        };
        let gfx_s = if self.profile.auto_quality {
            "Gráf Auto".to_string()
        } else {
            format!("Gráf {}", self.profile.graphics_quality)
        };
        let vol_bars = if self.profile.mute_audio {
            0
        } else {
            (self.profile.master_volume.clamp(0.0, 1.0) * 10.0).round() as u8
        };
        let hud_s = if self.profile.perf_overlay {
            "HUD ON"
        } else {
            "HUD OFF"
        };
        let afk_s = if self.anti_afk { "AFK ON" } else { "AFK OFF" };
        let eco_prefix = if self.profile.eco_mode { "Eco • " } else { "" };
        format!(
            "{}{} • {} • {} • {} • Som {}/10 • {} • {}",
            eco_prefix,
            fps_s,
            res_s,
            gfx_s,
            self.profile.renderer.short_label(),
            vol_bars,
            hud_s,
            afk_s
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default)]
    pub language: crate::i18n::AppLanguage,
    #[serde(default)]
    pub start_with_windows: bool,
    #[serde(default)]
    pub start_minimized_to_tray: bool,
    #[serde(default = "default_true")]
    pub auto_update: bool,
    #[serde(default)]
    pub pinned_version: Option<String>,
    #[serde(default = "default_github_repo")]
    pub github_repo: String,
}

fn default_github_repo() -> String {
    "TheKillerMRM/RbxMulti-Manager".to_string()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: crate::i18n::AppLanguage::Auto,
            start_with_windows: false,
            start_minimized_to_tray: false,
            auto_update: true,
            pinned_version: None,
            github_repo: default_github_repo(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedState {
    pub accounts: Vec<Account>,
    pub roblox_settings: RobloxSettings,
    pub fps_settings: FpsSettings,
    pub anti_afk_settings: AntiAfkSettings,
    pub launch_settings: LaunchSettings,
    #[serde(default)]
    pub perf_settings: PerfMonitorSettings,
    #[serde(default)]
    pub saved_config_profiles: Vec<SavedConfigProfile>,
    #[serde(default)]
    pub app_settings: AppSettings,
}

impl Default for PersistedState {
    fn default() -> Self {
        Self {
            accounts: default_demo_accounts(),
            roblox_settings: RobloxSettings::default(),
            fps_settings: FpsSettings::default(),
            anti_afk_settings: AntiAfkSettings::default(),
            launch_settings: LaunchSettings::default(),
            perf_settings: PerfMonitorSettings::default(),
            saved_config_profiles: Vec::new(),
            app_settings: AppSettings::default(),
        }
    }
}

pub fn default_demo_accounts() -> Vec<Account> {
    vec![
        Account {
            id: "demo-1".to_string(),
            username: "JogadorPrincipal".to_string(),
            display_name: "Conta Principal (Exemplo)".to_string(),
            user_id: 1000001,
            group: "Principal".to_string(),
            note: "Clique em '+ Adicionar Conta' para conectar sua conta real".to_string(),
            cookie_enc: String::new(),
            cookie_plain: String::new(),
            selected: true,
            status: AccountStatus::Demo,
            custom_fps: None,
            anti_afk: true,
            last_checked: "Demonstração".to_string(),
            is_demo: true,
            profile: AccountProfile::default(),
        },
        Account {
            id: "demo-2".to_string(),
            username: "FarmSecundaria".to_string(),
            display_name: "Alt de Farm (Exemplo)".to_string(),
            user_id: 1000002,
            group: "Farm".to_string(),
            note: "Modo Económico AFK ativo (mínimo de CPU e GPU)".to_string(),
            cookie_enc: String::new(),
            cookie_plain: String::new(),
            selected: true,
            status: AccountStatus::Demo,
            custom_fps: Some(24),
            anti_afk: true,
            last_checked: "Demonstração".to_string(),
            is_demo: true,
            profile: AccountProfile::eco_afk(),
        },
    ]
}
