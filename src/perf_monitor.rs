use crate::models::{
    OverlayItem, OverlayItemKind, OverlayLayout, OverlaySensor, PerfMonitorSettings,
};
use serde::Deserialize;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Deserialize)]
#[allow(dead_code)]
pub struct LiveHardwareSensor {
    pub id: String,
    pub name: String,
    pub group: String,
    pub hw: String,
    pub kind: String,
    pub unit: String,
    pub value: f32,
}

#[derive(Debug, Clone, Default)]
pub struct PidPerf {
    pub fps: Option<f32>,
    pub frametime_ms: Option<f32>,
    pub low1_fps: Option<f32>,
    pub frametime_samples: Vec<f32>,
    pub cpu_pct: f32,
    pub gpu_pct: f32,
    pub ram_mb: f32,
}

#[derive(Debug, Clone)]
pub struct PerfSnapshot {
    pub cpu_pct: f32,
    pub cpu_max_core: Option<f32>,
    pub cpu_temp_c: Option<f32>,
    pub cpu_clock_avg_mhz: Option<f32>,
    pub cpu_clock_max_mhz: Option<f32>,
    pub cpu_power_w: Option<f32>,
    pub cpu_voltage_v: Option<f32>,
    pub cpu_temp_source: String,
    pub cpu_name: String,

    pub gpu_pct: Option<f32>,
    pub gpu_temp_c: Option<f32>,
    pub gpu_hotspot_c: Option<f32>,
    pub gpu_clock_mhz: Option<f32>,
    pub gpu_mem_clock_mhz: Option<f32>,
    pub gpu_power_w: Option<f32>,
    pub gpu_voltage_v: Option<f32>,
    pub gpu_fan_pct: Option<f32>,
    pub gpu_fan_rpm: Option<f32>,
    pub vram_used_gb: Option<f32>,
    pub vram_total_gb: Option<f32>,
    pub vram_pct: Option<f32>,
    pub vram_temp_c: Option<f32>,
    pub gpu_name: String,
    pub gpu_backend: String,

    pub ram_used_gb: f32,
    pub ram_total_gb: f32,
    pub ram_pct: f32,

    pub disk_load_pct: Option<f32>,
    pub disk_temp_c: Option<f32>,
    pub mobo_temp_c: Option<f32>,
    pub dpc_latency_pct: Option<f32>,
    pub net_down_mbps: Option<f32>,
    pub net_up_mbps: Option<f32>,

    pub is_elevated: bool,
    pub etw_active: bool,
    pub etw_status: String,
    pub bridge_active: bool,
    pub per_pid: HashMap<u32, PidPerf>,
    pub live_sensors: Vec<LiveHardwareSensor>,
    pub fps_hist: Vec<f32>,
    pub frametime_hist: Vec<f32>,
    pub gpu_hist: Vec<f32>,
    pub cpu_hist: Vec<f32>,
    pub ram_hist: Vec<f32>,
    pub updated_at: Option<Instant>,
}

impl Default for PerfSnapshot {
    fn default() -> Self {
        Self {
            cpu_pct: 0.0,
            cpu_max_core: None,
            cpu_temp_c: None,
            cpu_clock_avg_mhz: None,
            cpu_clock_max_mhz: None,
            cpu_power_w: None,
            cpu_voltage_v: None,
            cpu_temp_source: "Aguardando".to_string(),
            cpu_name: "Processador".to_string(),
            gpu_pct: None,
            gpu_temp_c: None,
            gpu_hotspot_c: None,
            gpu_clock_mhz: None,
            gpu_mem_clock_mhz: None,
            gpu_power_w: None,
            gpu_voltage_v: None,
            gpu_fan_pct: None,
            gpu_fan_rpm: None,
            vram_used_gb: None,
            vram_total_gb: None,
            vram_pct: None,
            vram_temp_c: None,
            gpu_name: "Placa de Vídeo".to_string(),
            gpu_backend: "Detecção automática".to_string(),
            ram_used_gb: 0.0,
            ram_total_gb: 0.0,
            ram_pct: 0.0,
            disk_load_pct: None,
            disk_temp_c: None,
            mobo_temp_c: None,
            dpc_latency_pct: None,
            net_down_mbps: None,
            net_up_mbps: None,
            is_elevated: false,
            etw_active: false,
            etw_status: "Inativo".to_string(),
            bridge_active: false,
            per_pid: HashMap::new(),
            live_sensors: Vec::new(),
            fps_hist: Vec::new(),
            frametime_hist: Vec::new(),
            gpu_hist: Vec::new(),
            cpu_hist: Vec::new(),
            ram_hist: Vec::new(),
            updated_at: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PcLoadEstimate {
    pub gpu_tier_label: &'static str,
    pub cpu_threads: usize,
    pub per_inst_cpu_pct: f32,
    pub per_inst_gpu_pct: f32,
    pub per_inst_ram_gb: f32,
    pub total_cpu_pct: f32,
    pub total_gpu_pct: f32,
    pub total_ram_gb: f32,
    pub ram_total_gb: f32,
    pub max_recommended_60fps: usize,
    pub max_recommended_eco: usize,
}

fn classify_gpu_tier(gpu_name: &str, vram_total_gb: Option<f32>) -> (&'static str, f32) {
    let n = gpu_name.to_lowercase();
    let is_integrated = n.contains("uhd")
        || n.contains("iris")
        || n.contains("hd graphics")
        || n.contains("vega")
        || n.contains("radeon(tm) graphics")
        || n.contains("amd radeon graphics")
        || n.contains("microsoft basic");

    if !is_integrated {
        let high_end = [
            "4090", "4080", "4070", "5090", "5080", "5070", "3090", "3080", "7900", "7800",
            "9070", "6950", "6900", "6800",
        ];
        if high_end.iter().any(|k| n.contains(k)) || vram_total_gb.unwrap_or(0.0) >= 11.5 {
            return ("GPU Forte", 4.5);
        }

        let mid_range = [
            "4060", "5060", "3070", "3060", "2080", "2070", "2060", "1080", "1070", "1660",
            "7700", "7600", "6750", "6700", "6650", "6600", "5700", "5600", "a770", "a750",
            "b580", "b570",
        ];
        if mid_range.iter().any(|k| n.contains(k)) || vram_total_gb.unwrap_or(0.0) >= 5.5 {
            return ("GPU Intermediária", 7.5);
        }

        let entry_discrete = [
            "3050", "2050", "1650", "1630", "1060", "1050", "980", "970", "960", "6500", "6400",
            "5500", "590", "580", "570", "480", "470", "a580", "a380", "mx", "quadro", "rtx",
            "gtx", "rx ",
        ];
        if entry_discrete.iter().any(|k| n.contains(k)) || vram_total_gb.unwrap_or(0.0) >= 3.5 {
            return ("GPU Dedicada", 12.0);
        }
    }

    ("GPU Integrada", 21.0)
}

pub fn estimate_pc_load(
    snap: &PerfSnapshot,
    cpu_threads: usize,
    target_fps: u32,
    n_instances: usize,
    res: crate::models::ResolutionPreset,
    disable_shadows: bool,
    low_textures: bool,
    disable_post_fx: bool,
) -> PcLoadEstimate {
    let threads = cpu_threads.max(2);
    let ram_total = if snap.ram_total_gb > 1.0 {
        snap.ram_total_gb
    } else {
        16.0
    };
    let (gpu_tier_label, base_gpu_60) = classify_gpu_tier(&snap.gpu_name, snap.vram_total_gb);

    // Effective FPS curve (999 = unlocked, typical Roblox gameplay ceiling ~300-360 FPS)
    let fps_eff = if target_fps >= 999 {
        320.0
    } else {
        target_fps.clamp(5, 360) as f32
    };
    let cpu_fps_scale = (fps_eff / 60.0).powf(0.72);
    let gpu_fps_scale = (fps_eff / 60.0).powf(0.85);

    let res_gpu_scale = match res {
        crate::models::ResolutionPreset::Tiny360 => 0.30,
        crate::models::ResolutionPreset::Eco480 => 0.38,
        crate::models::ResolutionPreset::Small640 => 0.50,
        crate::models::ResolutionPreset::Mini800 => 0.62,
        crate::models::ResolutionPreset::Hd720 => 0.78,
        crate::models::ResolutionPreset::HdPlus900 => 0.90,
        crate::models::ResolutionPreset::Default | crate::models::ResolutionPreset::FullHd1080 => {
            1.0
        }
    };

    let mut gfx_gpu_scale = 1.0f32;
    if disable_shadows {
        gfx_gpu_scale *= 0.85;
    }
    if low_textures {
        gfx_gpu_scale *= 0.85;
    }
    if disable_post_fx {
        gfx_gpu_scale *= 0.90;
    }

    // 1 Roblox instance at 60 FPS uses ~0.70 of a logical CPU thread on average
    let per_inst_cpu = ((0.70 * cpu_fps_scale) / (threads as f32) * 100.0).clamp(0.8, 95.0);
    let per_inst_gpu =
        (base_gpu_60 * gpu_fps_scale * res_gpu_scale * gfx_gpu_scale).clamp(0.8, 95.0);
    let per_inst_ram = if low_textures { 0.60 } else { 0.85 };

    let count = n_instances.max(1) as f32;
    let total_cpu = (per_inst_cpu * count).min(100.0);
    let total_gpu = (per_inst_gpu * count).min(100.0);
    let total_ram = per_inst_ram * count;

    // Recommended capacity keeping ~20% CPU/GPU headroom and ~3.5 GB RAM for Windows
    let avail_ram = (ram_total - 3.5).max(2.0);
    let cpu_60_each = (0.70 / (threads as f32) * 100.0).max(1.0);
    let max_60 = ((80.0 / cpu_60_each)
        .min(80.0 / base_gpu_60.max(1.0))
        .min(avail_ram / 0.85))
    .floor()
    .clamp(1.0, 24.0) as usize;

    let cpu_eco_each = (0.70 * (24.0f32 / 60.0).powf(0.72) * 0.75 / (threads as f32) * 100.0).max(0.6);
    let gpu_eco_each = (base_gpu_60 * (24.0f32 / 60.0).powf(0.85) * 0.38 * 0.65).max(0.6);
    let max_eco = ((82.0 / cpu_eco_each)
        .min(82.0 / gpu_eco_each)
        .min(avail_ram / 0.55))
    .floor()
    .clamp(1.0, 32.0) as usize;

    PcLoadEstimate {
        gpu_tier_label,
        cpu_threads: threads,
        per_inst_cpu_pct: per_inst_cpu,
        per_inst_gpu_pct: per_inst_gpu,
        per_inst_ram_gb: per_inst_ram,
        total_cpu_pct: total_cpu,
        total_gpu_pct: total_gpu,
        total_ram_gb: total_ram,
        ram_total_gb: ram_total,
        max_recommended_60fps: max_60,
        max_recommended_eco: max_eco,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlayTarget {
    pub pid: u32,
    pub hwnd: isize,
    pub label: String,
    pub target_fps_hint: Option<u32>,
}

#[derive(Debug, Clone, Default)]
struct MonitorControl {
    monitoring_active: bool,
    tracked_pids: Vec<u32>,
    overlay_targets: Vec<OverlayTarget>,
    settings: PerfMonitorSettings,
    shutdown: bool,
}

pub struct PerfMonitorEngine {
    snapshot: Arc<Mutex<Arc<PerfSnapshot>>>,
    control: Arc<Mutex<MonitorControl>>,
    #[cfg(windows)]
    _started: bool,
}

impl PerfMonitorEngine {
    pub fn new(automated: bool) -> Self {
        let mut init_snap = PerfSnapshot::default();
        init_snap.is_elevated = is_elevated();
        if !automated {
            #[cfg(windows)]
            {
                init_snap.cpu_name = win_impl::read_cpu_name();
                init_snap.gpu_name = win_impl::read_gpu_name();
                let (ram_used, ram_total, ram_pct) = win_impl::sample_system_ram();
                init_snap.ram_used_gb = ram_used;
                init_snap.ram_total_gb = ram_total;
                init_snap.ram_pct = ram_pct;
            }
        } else {
            init_snap.cpu_name = "AMD Ryzen 7 5700X".to_string();
            init_snap.gpu_name = "AMD Radeon RX 6600".to_string();
            init_snap.cpu_pct = 18.4;
            init_snap.cpu_max_core = Some(42.0);
            init_snap.cpu_temp_c = Some(54.0);
            init_snap.cpu_clock_avg_mhz = Some(4250.0);
            init_snap.cpu_clock_max_mhz = Some(4650.0);
            init_snap.cpu_power_w = Some(46.0);
            init_snap.cpu_voltage_v = Some(1.24);
            init_snap.cpu_temp_source = "PawnIO / LHM".to_string();
            init_snap.gpu_pct = Some(26.0);
            init_snap.gpu_temp_c = Some(48.0);
            init_snap.gpu_hotspot_c = Some(53.0);
            init_snap.gpu_clock_mhz = Some(1820.0);
            init_snap.gpu_mem_clock_mhz = Some(1742.0);
            init_snap.gpu_power_w = Some(42.0);
            init_snap.gpu_voltage_v = Some(0.82);
            init_snap.gpu_fan_pct = Some(41.0);
            init_snap.gpu_fan_rpm = Some(1440.0);
            init_snap.vram_used_gb = Some(3.6);
            init_snap.vram_total_gb = Some(8.0);
            init_snap.vram_pct = Some(45.0);
            init_snap.vram_temp_c = Some(50.0);
            init_snap.gpu_backend = "LHM + AMD ADL".to_string();
            init_snap.ram_used_gb = 9.4;
            init_snap.ram_total_gb = 16.0;
            init_snap.ram_pct = 58.8;
            init_snap.disk_load_pct = Some(4.0);
            init_snap.disk_temp_c = Some(39.0);
            init_snap.mobo_temp_c = Some(36.0);
            init_snap.dpc_latency_pct = Some(0.4);
            init_snap.net_down_mbps = Some(1.2);
            init_snap.net_up_mbps = Some(0.3);
            init_snap.is_elevated = true;
            init_snap.etw_active = true;
            init_snap.bridge_active = true;
            init_snap.etw_status = "Ativo (ETW Present)".to_string();
            init_snap.per_pid.insert(
                41024,
                PidPerf {
                    fps: Some(143.6),
                    frametime_ms: Some(6.9),
                    low1_fps: Some(128.4),
                    frametime_samples: vec![6.8, 7.0, 6.9, 7.1, 6.8, 6.9, 7.0, 6.9, 6.8, 7.2, 6.9, 6.9],
                    cpu_pct: 8.6,
                    gpu_pct: 15.2,
                    ram_mb: 1180.0,
                },
            );
            init_snap.per_pid.insert(
                41892,
                PidPerf {
                    fps: Some(30.0),
                    frametime_ms: Some(33.3),
                    low1_fps: Some(29.1),
                    frametime_samples: vec![33.2, 33.4, 33.3, 33.1, 33.5, 33.3, 33.2, 33.4, 33.3, 33.2, 33.4, 33.3],
                    cpu_pct: 5.4,
                    gpu_pct: 6.8,
                    ram_mb: 720.0,
                },
            );
            init_snap.per_pid.insert(
                42310,
                PidPerf {
                    fps: Some(24.0),
                    frametime_ms: Some(41.6),
                    low1_fps: Some(23.5),
                    frametime_samples: vec![41.5, 41.7, 41.6, 41.8, 41.5, 41.6, 41.7, 41.6, 41.5, 41.7, 41.6, 41.6],
                    cpu_pct: 3.1,
                    gpu_pct: 3.4,
                    ram_mb: 495.0,
                },
            );
            init_snap.fps_hist = vec![
                60.0, 59.0, 60.0, 61.0, 58.0, 60.0, 60.0, 57.0, 60.0, 60.0, 59.0, 60.0, 61.0,
                60.0, 58.0, 60.0, 59.0, 60.0, 60.0, 61.0, 59.0, 60.0, 58.0, 60.0,
            ];
            init_snap.frametime_hist = vec![
                16.5, 16.8, 16.6, 16.4, 17.5, 16.7, 16.5, 18.2, 16.6, 16.5, 16.9, 16.6, 16.3,
                16.7, 17.4, 16.5, 16.8, 16.6, 16.5, 16.4, 17.0, 16.6, 17.2, 16.6,
            ];
            init_snap.gpu_hist = vec![
                24.0, 25.0, 26.0, 28.0, 27.0, 25.0, 26.0, 29.0, 27.0, 26.0, 25.0, 26.0, 28.0,
                27.0, 26.0, 25.0, 26.0, 27.0, 26.0, 25.0, 26.0, 27.0, 26.0, 26.0,
            ];
            init_snap.cpu_hist = vec![
                16.0, 18.0, 19.0, 17.0, 20.0, 18.0, 17.0, 19.0, 21.0, 18.0, 17.0, 18.0, 19.0,
                18.0, 17.0, 18.0, 19.0, 18.0, 17.0, 18.0, 19.0, 18.0, 18.0, 18.4,
            ];
            init_snap.ram_hist = vec![58.8; 24];
        }

        let snapshot = Arc::new(Mutex::new(Arc::new(init_snap)));
        let control = Arc::new(Mutex::new(MonitorControl::default()));

        #[cfg(windows)]
        let started = if !automated {
            let s_tel = Arc::clone(&snapshot);
            let c_tel = Arc::clone(&control);
            std::thread::Builder::new()
                .name("rbx-perf-telemetry".to_string())
                .spawn(move || win_impl::telemetry_thread_main(s_tel, c_tel))
                .ok();

            let s_ovl = Arc::clone(&snapshot);
            let c_ovl = Arc::clone(&control);
            std::thread::Builder::new()
                .name("rbx-perf-overlay".to_string())
                .spawn(move || win_impl::overlay_thread_main(s_ovl, c_ovl))
                .ok();
            true
        } else {
            false
        };

        Self {
            snapshot,
            control,
            #[cfg(windows)]
            _started: started,
        }
    }

    pub fn update_control(
        &self,
        monitoring_active: bool,
        tracked_pids: Vec<u32>,
        overlay_targets: Vec<OverlayTarget>,
        settings: PerfMonitorSettings,
    ) {
        if let Ok(mut ctrl) = self.control.lock() {
            ctrl.monitoring_active = monitoring_active;
            ctrl.tracked_pids = tracked_pids;
            ctrl.overlay_targets = overlay_targets;
            ctrl.settings = settings;
        }
    }

    pub fn snapshot(&self) -> Arc<PerfSnapshot> {
        self.snapshot
            .lock()
            .map(|s| Arc::clone(&*s))
            .unwrap_or_else(|_| Arc::new(PerfSnapshot::default()))
    }
}

impl Drop for PerfMonitorEngine {
    fn drop(&mut self) {
        if let Ok(mut ctrl) = self.control.lock() {
            ctrl.shutdown = true;
            ctrl.monitoring_active = false;
            ctrl.overlay_targets.clear();
        }
        #[cfg(windows)]
        win_impl::stop_etw_session_now();
    }
}

pub fn is_elevated() -> bool {
    #[cfg(windows)]
    {
        win_impl::is_process_elevated()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

pub fn restart_as_admin() -> Result<(), String> {
    #[cfg(windows)]
    {
        win_impl::restart_exe_as_admin("--tab 5")
    }
    #[cfg(not(windows))]
    {
        Err("Disponível apenas no Windows.".to_string())
    }
}

pub fn restart_as_admin_with_args(params: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        win_impl::restart_exe_as_admin(params)
    }
    #[cfg(not(windows))]
    {
        let _ = params;
        Err("Disponível apenas no Windows.".to_string())
    }
}

/// Helper for formatting sensor readout concisely.
pub fn format_temp(temp: Option<f32>, is_elevated: bool) -> String {
    match temp {
        Some(t) => format!("{:.0}°C", t),
        None => {
            if is_elevated {
                "—".to_string()
            } else {
                "— (Admin)".to_string()
            }
        }
    }
}

pub fn local_clock_hms() -> String {
    #[cfg(windows)]
    {
        win_impl::local_time_hms()
    }
    #[cfg(not(windows))]
    {
        "00:00:00".to_string()
    }
}

/// Checks whether a sensor is enabled by the top-level quick toggles on Painel & Contas.
pub fn is_sensor_quick_enabled(sensor: OverlaySensor, settings: &PerfMonitorSettings) -> bool {
    match sensor {
        OverlaySensor::Fps | OverlaySensor::Low1Fps | OverlaySensor::Frametime => settings.show_fps,
        OverlaySensor::GpuLoad
        | OverlaySensor::GpuClock
        | OverlaySensor::GpuMemClock
        | OverlaySensor::GpuPower
        | OverlaySensor::GpuVoltage
        | OverlaySensor::GpuFanPct
        | OverlaySensor::GpuFanRpm
        | OverlaySensor::VramUsedGb
        | OverlaySensor::VramPct => settings.show_gpu_load,
        OverlaySensor::GpuTemp | OverlaySensor::GpuHotspot | OverlaySensor::VramTemp => {
            settings.show_gpu_temp
        }
        OverlaySensor::CpuLoad
        | OverlaySensor::CpuMaxCore
        | OverlaySensor::CpuClockAvg
        | OverlaySensor::CpuClockMax
        | OverlaySensor::CpuPower
        | OverlaySensor::CpuVoltage => settings.show_cpu_load,
        OverlaySensor::CpuTemp => settings.show_cpu_temp,
        OverlaySensor::RamUsedGb | OverlaySensor::RamPct | OverlaySensor::RobloxRamMb => {
            settings.show_ram
        }
        OverlaySensor::DiskLoad
        | OverlaySensor::DiskTemp
        | OverlaySensor::MoboTemp
        | OverlaySensor::DpcLatency
        | OverlaySensor::NetDownMbps
        | OverlaySensor::NetUpMbps => true,
    }
}

/// Reads either a custom raw LHM hardware sensor (by ID) or a standard HyperCore OverlaySensor.
pub fn read_item_sensor_value(
    item: &OverlayItem,
    snap: &PerfSnapshot,
    pid: u32,
    target_fps_hint: Option<u32>,
) -> (Option<f32>, String) {
    if let Some(ref cid) = item.custom_sensor_id {
        if let Some(s) = snap.live_sensors.iter().find(|x| &x.id == cid) {
            let txt = if s.unit == "V" {
                format!("{:.3}", s.value)
            } else if s.unit == "GB" || s.unit == "MB/s" {
                format!("{:.1}", s.value)
            } else {
                format!("{:.0}", s.value)
            };
            return (Some(s.value), txt);
        }
        return (None, "—".to_string());
    }
    read_sensor_value(item.sensor, snap, pid, target_fps_hint)
}

/// Single source of truth for reading any sensor value + formatted string (shared by Editor Preview & Live HUD).
pub fn read_sensor_value(
    sensor: OverlaySensor,
    snap: &PerfSnapshot,
    pid: u32,
    target_fps_hint: Option<u32>,
) -> (Option<f32>, String) {
    let pid_perf = snap.per_pid.get(&pid).or_else(|| {
        if pid == 0 {
            snap.per_pid.values().next()
        } else {
            None
        }
    });
    match sensor {
        OverlaySensor::Fps => {
            if let Some(f) = pid_perf.and_then(|p| p.fps) {
                (Some(f), format!("{:.0}", f))
            } else if let Some(h) = target_fps_hint {
                (
                    Some(h as f32),
                    if snap.etw_active {
                        format!("{}", h)
                    } else {
                        format!("~{}", h)
                    },
                )
            } else {
                (
                    None,
                    if snap.etw_active {
                        "—".to_string()
                    } else {
                        "Adm".to_string()
                    },
                )
            }
        }
        OverlaySensor::Low1Fps => {
            if let Some(l) = pid_perf.and_then(|p| p.low1_fps) {
                (Some(l), format!("{:.0}", l))
            } else if let Some(h) = target_fps_hint {
                let est = (h as f32 * 0.90).max(1.0);
                (Some(est), format!("{:.0}", est))
            } else {
                (None, "—".to_string())
            }
        }
        OverlaySensor::Frametime => {
            if let Some(ft) = pid_perf.and_then(|p| p.frametime_ms) {
                (Some(ft), format!("{:.1}", ft))
            } else if let Some(h) = target_fps_hint {
                let ft = 1000.0 / (h.max(1) as f32);
                (Some(ft), format!("{:.1}", ft))
            } else {
                (None, "—".to_string())
            }
        }
        OverlaySensor::GpuLoad => {
            let v = snap.gpu_pct.or_else(|| pid_perf.map(|p| p.gpu_pct));
            match v {
                Some(x) => (Some(x), format!("{:.0}", x.clamp(0.0, 100.0))),
                None => (None, "—".to_string()),
            }
        }
        OverlaySensor::GpuTemp => match snap.gpu_temp_c {
            Some(t) => (Some(t), format!("{:.0}", t)),
            None => (None, "—".to_string()),
        },
        OverlaySensor::GpuHotspot => match snap.gpu_hotspot_c {
            Some(t) => (Some(t), format!("{:.0}", t)),
            None => (None, "—".to_string()),
        },
        OverlaySensor::GpuClock => match snap.gpu_clock_mhz {
            Some(c) => (Some(c), format!("{:.0}", c)),
            None => (None, "—".to_string()),
        },
        OverlaySensor::GpuMemClock => match snap.gpu_mem_clock_mhz {
            Some(c) => (Some(c), format!("{:.0}", c)),
            None => (None, "—".to_string()),
        },
        OverlaySensor::GpuPower => match snap.gpu_power_w {
            Some(w) => (Some(w), format!("{:.0}", w)),
            None => (None, "—".to_string()),
        },
        OverlaySensor::GpuVoltage => match snap.gpu_voltage_v {
            Some(v) => (Some(v), format!("{:.3}", v)),
            None => (None, "—".to_string()),
        },
        OverlaySensor::GpuFanPct => match snap.gpu_fan_pct {
            Some(p) => (Some(p), format!("{:.0}", p)),
            None => (None, "—".to_string()),
        },
        OverlaySensor::GpuFanRpm => match snap.gpu_fan_rpm {
            Some(r) => (Some(r), format!("{:.0}", r)),
            None => (None, "—".to_string()),
        },
        OverlaySensor::VramUsedGb => match snap.vram_used_gb {
            Some(g) => (Some(g), format!("{:.1}", g)),
            None => (None, "—".to_string()),
        },
        OverlaySensor::VramPct => match snap.vram_pct {
            Some(p) => (Some(p), format!("{:.0}", p.clamp(0.0, 100.0))),
            None => (None, "—".to_string()),
        },
        OverlaySensor::VramTemp => match snap.vram_temp_c {
            Some(t) => (Some(t), format!("{:.0}", t)),
            None => (None, "—".to_string()),
        },
        OverlaySensor::CpuLoad => (
            Some(snap.cpu_pct),
            format!("{:.0}", snap.cpu_pct.clamp(0.0, 100.0)),
        ),
        OverlaySensor::CpuMaxCore => match snap.cpu_max_core {
            Some(p) => (Some(p), format!("{:.0}", p.clamp(0.0, 100.0))),
            None => (None, "—".to_string()),
        },
        OverlaySensor::CpuTemp => match snap.cpu_temp_c {
            Some(t) => (Some(t), format!("{:.0}", t)),
            None => (
                None,
                if snap.is_elevated { "—" } else { "Adm" }.to_string(),
            ),
        },
        OverlaySensor::CpuClockAvg => match snap.cpu_clock_avg_mhz {
            Some(c) => (Some(c), format!("{:.0}", c)),
            None => (None, "—".to_string()),
        },
        OverlaySensor::CpuClockMax => match snap.cpu_clock_max_mhz {
            Some(c) => (Some(c), format!("{:.0}", c)),
            None => (None, "—".to_string()),
        },
        OverlaySensor::CpuPower => match snap.cpu_power_w {
            Some(w) => (Some(w), format!("{:.0}", w)),
            None => (None, "—".to_string()),
        },
        OverlaySensor::CpuVoltage => match snap.cpu_voltage_v {
            Some(v) => (Some(v), format!("{:.3}", v)),
            None => (None, "—".to_string()),
        },
        OverlaySensor::RamUsedGb => {
            if snap.ram_total_gb > 0.1 {
                (Some(snap.ram_used_gb), format!("{:.1}", snap.ram_used_gb))
            } else {
                (None, "—".to_string())
            }
        }
        OverlaySensor::RamPct => (
            Some(snap.ram_pct),
            format!("{:.0}", snap.ram_pct.clamp(0.0, 100.0)),
        ),
        OverlaySensor::RobloxRamMb => {
            let mb = pid_perf.map(|p| p.ram_mb).unwrap_or_else(|| {
                let total: f32 = snap.per_pid.values().map(|p| p.ram_mb).sum();
                if total > 0.0 {
                    total
                } else {
                    480.0
                }
            });
            (Some(mb), format!("{:.0}", mb))
        }
        OverlaySensor::DiskLoad => match snap.disk_load_pct {
            Some(p) => (Some(p), format!("{:.0}", p.clamp(0.0, 100.0))),
            None => (None, "—".to_string()),
        },
        OverlaySensor::DiskTemp => match snap.disk_temp_c {
            Some(t) => (Some(t), format!("{:.0}", t)),
            None => (None, "—".to_string()),
        },
        OverlaySensor::MoboTemp => match snap.mobo_temp_c {
            Some(t) => (Some(t), format!("{:.0}", t)),
            None => (None, "—".to_string()),
        },
        OverlaySensor::DpcLatency => match snap.dpc_latency_pct {
            Some(p) => (Some(p), format!("{:.1}", p.clamp(0.0, 100.0))),
            None => (None, "—".to_string()),
        },
        OverlaySensor::NetDownMbps => match snap.net_down_mbps {
            Some(v) => (Some(v), format!("{:.1}", v)),
            None => (None, "—".to_string()),
        },
        OverlaySensor::NetUpMbps => match snap.net_up_mbps {
            Some(v) => (Some(v), format!("{:.1}", v)),
            None => (None, "—".to_string()),
        },
    }
}

pub fn sensor_history<'a>(sensor: OverlaySensor, snap: &'a PerfSnapshot) -> &'a [f32] {
    match sensor {
        OverlaySensor::Fps | OverlaySensor::Low1Fps => &snap.fps_hist,
        OverlaySensor::Frametime => &snap.frametime_hist,
        OverlaySensor::GpuLoad
        | OverlaySensor::GpuTemp
        | OverlaySensor::GpuHotspot
        | OverlaySensor::GpuClock
        | OverlaySensor::GpuMemClock
        | OverlaySensor::GpuPower
        | OverlaySensor::GpuVoltage
        | OverlaySensor::GpuFanPct
        | OverlaySensor::GpuFanRpm
        | OverlaySensor::VramUsedGb
        | OverlaySensor::VramPct
        | OverlaySensor::VramTemp => &snap.gpu_hist,
        OverlaySensor::CpuLoad
        | OverlaySensor::CpuMaxCore
        | OverlaySensor::CpuTemp
        | OverlaySensor::CpuClockAvg
        | OverlaySensor::CpuClockMax
        | OverlaySensor::CpuPower
        | OverlaySensor::CpuVoltage => &snap.cpu_hist,
        _ => &snap.ram_hist,
    }
}

/// Builds the list of active (label, value, color_rgb) pills for a window overlay based on settings.
pub fn build_overlay_items(
    settings: &PerfMonitorSettings,
    snap: &PerfSnapshot,
    pid: u32,
    target_fps_hint: Option<u32>,
) -> Vec<(String, String, (u8, u8, u8))> {
    let mut items = Vec::new();
    let pid_perf = snap.per_pid.get(&pid);

    if settings.show_fps {
        if let Some(fps) = pid_perf.and_then(|p| p.fps) {
            let col = if fps >= 55.0 {
                (16, 185, 129) // emerald
            } else if fps >= 28.0 {
                (245, 158, 11) // amber
            } else {
                (244, 63, 94) // rose
            };
            items.push(("FPS".to_string(), format!("{:.0}", fps), col));
        } else if let Some(hint) = target_fps_hint {
            items.push((
                "FPS".to_string(),
                if snap.etw_active {
                    "0".to_string()
                } else {
                    format!("~{}", hint)
                },
                (148, 163, 184),
            ));
        } else {
            items.push((
                "FPS".to_string(),
                if snap.etw_active {
                    "—".to_string()
                } else {
                    "Adm".to_string()
                },
                (148, 163, 184),
            ));
        }
    }

    if settings.show_gpu_load {
        let gpu_v = snap.gpu_pct.or_else(|| pid_perf.map(|p| p.gpu_pct));
        let txt = match gpu_v {
            Some(v) => format!("{:.0}%", v.clamp(0.0, 100.0)),
            None => "—".to_string(),
        };
        items.push(("GPU".to_string(), txt, (56, 189, 248)));
    }

    if settings.show_gpu_temp {
        let (txt, col) = match snap.gpu_temp_c {
            Some(t) => {
                let c = if t >= 82.0 {
                    (244, 63, 94)
                } else if t >= 68.0 {
                    (245, 158, 11)
                } else {
                    (56, 189, 248)
                };
                (format!("{:.0}°C", t), c)
            }
            None => ("—".to_string(), (148, 163, 184)),
        };
        items.push(("GPU°".to_string(), txt, col));
    }

    if settings.show_cpu_load {
        let txt = format!("{:.0}%", snap.cpu_pct.clamp(0.0, 100.0));
        items.push(("CPU".to_string(), txt, (129, 140, 248)));
    }

    if settings.show_cpu_temp {
        let (txt, col) = match snap.cpu_temp_c {
            Some(t) => {
                let c = if t >= 85.0 {
                    (244, 63, 94)
                } else if t >= 70.0 {
                    (245, 158, 11)
                } else {
                    (129, 140, 248)
                };
                (format!("{:.0}°C", t), c)
            }
            None => (
                if snap.is_elevated { "—" } else { "Adm" }.to_string(),
                (148, 163, 184),
            ),
        };
        items.push(("CPU°".to_string(), txt, col));
    }

    if settings.show_ram {
        let txt = if let Some(p) = pid_perf {
            if p.ram_mb > 1.0 {
                if p.ram_mb >= 1024.0 {
                    format!("{:.1}G", p.ram_mb / 1024.0)
                } else {
                    format!("{:.0}M", p.ram_mb)
                }
            } else {
                format!("{:.0}%", snap.ram_pct)
            }
        } else {
            format!("{:.1}G", snap.ram_used_gb)
        };
        items.push(("RAM".to_string(), txt, (192, 132, 252)));
    }

    items
}

#[cfg(windows)]
mod win_impl {
    use super::*;
    use std::ffi::{c_void, CStr, OsStr};
    use std::io::{BufRead, BufReader};
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::process::CommandExt;
    use std::path::PathBuf;
    use std::process::{Child, Command, Stdio};
    use std::ptr;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::OnceLock;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{
        FreeLibrary, COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
    };
    use windows::Win32::Graphics::Gdi::{
        BeginPaint, BitBlt, ClientToScreen, CreateCompatibleBitmap, CreateCompatibleDC,
        CreateFontW, CreatePen, CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, EndPaint,
        EnumDisplayDevicesW, FillRect, InvalidateRect, LineTo, MoveToEx, Polygon, RoundRect,
        SelectObject, SetBkMode, SetTextColor, DISPLAY_DEVICEW, DT_LEFT, DT_NOCLIP, DT_RIGHT,
        DT_SINGLELINE, DT_VCENTER, FONT_CHARSET, FONT_CLIP_PRECISION, FONT_OUTPUT_PRECISION,
        FONT_QUALITY, FW_BOLD, FW_NORMAL, FW_SEMIBOLD, PAINTSTRUCT, PS_SOLID, SRCCOPY, TRANSPARENT,
    };
    use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClassNameW,
        GetClientRect, GetForegroundWindow, GetWindow, GetWindowLongW, GetWindowRect, IsIconic,
        IsWindow, IsWindowVisible, PeekMessageW, RegisterClassW, SetLayeredWindowAttributes,
        SetWindowPos, ShowWindow, TranslateMessage, GWL_EXSTYLE, GW_HWNDPREV, HWND_TOPMOST,
        LWA_ALPHA, LWA_COLORKEY, MSG, PM_REMOVE, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE,
        SW_SHOWNOACTIVATE, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
        WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
    };

    #[repr(C)]
    #[derive(Default)]
    struct SystemTimeWin {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        millis: u16,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetLocalTime(st: *mut SystemTimeWin);
        fn QueryPerformanceFrequency(lp_frequency: *mut i64) -> i32;
    }

    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmGetWindowAttribute(
            hwnd: HWND,
            dw_attribute: u32,
            pv_attribute: *mut c_void,
            cb_attribute: u32,
        ) -> i32;
    }

    unsafe fn is_window_cloaked(hwnd: HWND) -> bool {
        let mut cloaked: u32 = 0;
        let hr = DwmGetWindowAttribute(
            hwnd,
            14, // DWMWA_CLOAKED
            &mut cloaked as *mut u32 as *mut c_void,
            std::mem::size_of::<u32>() as u32,
        );
        hr == 0 && cloaked != 0
    }

    fn qpc_freq_hz() -> f64 {
        static FREQ: OnceLock<f64> = OnceLock::new();
        *FREQ.get_or_init(|| {
            let mut f: i64 = 10_000_000;
            unsafe {
                let _ = QueryPerformanceFrequency(&mut f);
            }
            (f.max(1)) as f64
        })
    }

    /// Checks whether any visible non-overlay window sitting ABOVE `target_hwnd` in Z-order
    /// covers the overlay's target rectangle (prevents the Roblox HUD from drawing over RbxMulti Manager!).
    unsafe fn is_overlay_rect_occluded(
        target_hwnd: HWND,
        ox: i32,
        oy: i32,
        ov_w: i32,
        ov_h: i32,
        own_overlays: &HashMap<u32, HWND>,
    ) -> bool {
        // When Roblox itself is the active foreground window, never let invisible system/GPU layers hide the HUD!
        if GetForegroundWindow() == target_hwnd {
            return false;
        }

        let ov_right = ox + ov_w;
        let ov_bottom = oy + ov_h;
        let ov_area = (ov_w.max(1) as i64) * (ov_h.max(1) as i64);
        let cx = ox + ov_w / 2;
        let cy = oy + ov_h / 2;

        let mut cur = target_hwnd;
        for _ in 0..256 {
            let Ok(prev) = GetWindow(cur, GW_HWNDPREV) else {
                break;
            };
            if prev.0.is_null() {
                break;
            }
            cur = prev;
            if own_overlays.values().any(|&h| h == cur) {
                continue;
            }
            if !IsWindowVisible(cur).as_bool() || IsIconic(cur).as_bool() {
                continue;
            }
            // Skip DWM-cloaked invisible Windows 10/11 UWP/system windows
            if is_window_cloaked(cur) {
                continue;
            }
            // Skip click-through layered overlays (AMD Adrenalin, Xbox Game Bar, Discord, RTSS, etc.)
            let ex_style = GetWindowLongW(cur, GWL_EXSTYLE) as u32;
            if (ex_style & WS_EX_TRANSPARENT.0) != 0 && (ex_style & WS_EX_LAYERED.0) != 0 {
                continue;
            }
            // Ignore transparent/tooltip/shell helper classes that shouldn't occlude
            let mut cls = [0u16; 64];
            let clen = GetClassNameW(cur, &mut cls) as usize;
            if clen > 0 {
                let cname = String::from_utf16_lossy(&cls[..clen]);
                if cname == "RbxMultiPerfHudOverlay"
                    || cname == "Progman"
                    || cname == "WorkerW"
                    || cname == "Shell_TrayWnd"
                    || cname == "Shell_SecondaryTrayWnd"
                    || cname == "tooltips_class32"
                    || cname == "Windows.UI.Core.CoreWindow"
                    || cname.contains("Xaml_WindowedPopupClass")
                {
                    continue;
                }
            }
            let mut wr = RECT::default();
            if GetWindowRect(cur, &mut wr).is_err() {
                continue;
            }
            let ww = wr.right - wr.left;
            let wh = wr.bottom - wr.top;
            if ww < 40 || wh < 30 {
                continue;
            }
            let ix0 = ox.max(wr.left);
            let iy0 = oy.max(wr.top);
            let ix1 = ov_right.min(wr.right);
            let iy1 = ov_bottom.min(wr.bottom);
            if ix1 > ix0 && iy1 > iy0 {
                let inter = ((ix1 - ix0) as i64) * ((iy1 - iy0) as i64);
                let covers_center = cx >= wr.left && cx <= wr.right && cy >= wr.top && cy <= wr.bottom;
                if covers_center || inter * 100 >= ov_area * 30 {
                    return true;
                }
            }
        }
        false
    }

    pub fn local_time_hms() -> String {
        let mut st = SystemTimeWin::default();
        unsafe { GetLocalTime(&mut st) };
        format!("{:02}:{:02}:{:02}", st.hour, st.minute, st.second)
    }

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    // =========================================================================
    // Elevation & Restart as Admin
    // =========================================================================

    #[repr(C)]
    struct TokenElevation {
        token_is_elevated: u32,
    }

    #[link(name = "advapi32")]
    extern "system" {
        fn OpenProcessToken(
            process_handle: *mut c_void,
            desired_access: u32,
            token_handle: *mut *mut c_void,
        ) -> i32;
        fn GetTokenInformation(
            token_handle: *mut c_void,
            token_info_class: u32,
            token_info: *mut c_void,
            token_info_len: u32,
            return_len: *mut u32,
        ) -> i32;
        fn RegGetValueW(
            hkey: isize,
            sub_key: *const u16,
            value: *const u16,
            flags: u32,
            pdw_type: *mut u32,
            pv_data: *mut c_void,
            pcb_data: *mut u32,
        ) -> i32;
    }

    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            hwnd: *mut c_void,
            operation: *const u16,
            file: *const u16,
            parameters: *const u16,
            directory: *const u16,
            show_cmd: i32,
        ) -> isize;
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct FileTime {
        low: u32,
        high: u32,
    }

    impl FileTime {
        fn to_u64(self) -> u64 {
            ((self.high as u64) << 32) | (self.low as u64)
        }
    }

    #[repr(C)]
    #[derive(Default)]
    struct ProcessMemoryCounters {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn GetSystemTimes(
            idle: *mut FileTime,
            kernel: *mut FileTime,
            user: *mut FileTime,
        ) -> i32;
        fn GetProcessTimes(
            process: *mut c_void,
            creation: *mut FileTime,
            exit: *mut FileTime,
            kernel: *mut FileTime,
            user: *mut FileTime,
        ) -> i32;
        fn K32GetProcessMemoryInfo(
            process: *mut c_void,
            ppsmem_counters: *mut ProcessMemoryCounters,
            cb: u32,
        ) -> i32;
    }

    pub fn is_process_elevated() -> bool {
        use windows_sys::Win32::Foundation::CloseHandle;
        const TOKEN_QUERY: u32 = 0x0008;
        const TOKEN_ELEVATION_CLASS: u32 = 20;
        unsafe {
            let mut tok: *mut c_void = ptr::null_mut();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut tok) == 0 {
                return false;
            }
            let mut elev = TokenElevation {
                token_is_elevated: 0,
            };
            let mut ret_len: u32 = 0;
            let ok = GetTokenInformation(
                tok,
                TOKEN_ELEVATION_CLASS,
                &mut elev as *mut _ as *mut c_void,
                std::mem::size_of::<TokenElevation>() as u32,
                &mut ret_len,
            );
            CloseHandle(tok as _);
            ok != 0 && elev.token_is_elevated != 0
        }
    }

    pub fn restart_exe_as_admin(args_str: &str) -> Result<(), String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let verb = to_wide("runas");
        let file = to_wide(&exe.to_string_lossy());
        let params = to_wide(args_str);
        let dir = exe
            .parent()
            .map(|p| to_wide(&p.to_string_lossy()))
            .unwrap_or_else(|| vec![0]);
        let res = unsafe {
            ShellExecuteW(
                ptr::null_mut(),
                verb.as_ptr(),
                file.as_ptr(),
                if args_str.is_empty() {
                    ptr::null()
                } else {
                    params.as_ptr()
                },
                dir.as_ptr(),
                1,
            )
        };
        if res > 32 {
            Ok(())
        } else {
            Err("Permissão de Administrador cancelada ou negada.".to_string())
        }
    }

    pub fn read_cpu_name() -> String {
        const HKEY_LOCAL_MACHINE: isize = 0x8000_0002u32 as i32 as isize;
        const RRF_RT_REG_SZ: u32 = 0x0000_0002;
        let sub = to_wide(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0");
        let val = to_wide("ProcessorNameString");
        let mut buf = [0u16; 128];
        let mut cb: u32 = (buf.len() * 2) as u32;
        let rc = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                sub.as_ptr(),
                val.as_ptr(),
                RRF_RT_REG_SZ,
                ptr::null_mut(),
                buf.as_mut_ptr() as *mut c_void,
                &mut cb,
            )
        };
        if rc == 0 {
            let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            let name = String::from_utf16_lossy(&buf[..len]).trim().to_string();
            if !name.is_empty() {
                return name
                    .replace("8-Core Processor", "")
                    .replace("6-Core Processor", "")
                    .replace("12-Core Processor", "")
                    .replace("16-Core Processor", "")
                    .trim()
                    .to_string();
            }
        }
        "Processador".to_string()
    }

    pub fn read_gpu_name() -> String {
        let mut dev = DISPLAY_DEVICEW::default();
        dev.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
        for i in 0..8 {
            let ok = unsafe { EnumDisplayDevicesW(PCWSTR::null(), i, &mut dev, 0) };
            if !ok.as_bool() {
                break;
            }
            let len = dev
                .DeviceString
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(dev.DeviceString.len());
            let name = String::from_utf16_lossy(&dev.DeviceString[..len])
                .trim()
                .to_string();
            if !name.is_empty() && !name.to_ascii_lowercase().contains("microsoft basic") {
                return name;
            }
        }
        "Placa de Vídeo".to_string()
    }

    // =========================================================================
    // CPU % & RAM (System + Per-PID)
    // =========================================================================

    struct CpuTracker {
        prev_idle: u64,
        prev_kernel: u64,
        prev_user: u64,
        has_prev: bool,
        num_cpus: f32,
        pid_prev: HashMap<u32, (u64, Instant)>,
    }

    impl CpuTracker {
        fn new() -> Self {
            let num_cpus = std::thread::available_parallelism()
                .map(|n| n.get() as f32)
                .unwrap_or(4.0)
                .max(1.0);
            Self {
                prev_idle: 0,
                prev_kernel: 0,
                prev_user: 0,
                has_prev: false,
                num_cpus,
                pid_prev: HashMap::new(),
            }
        }

        fn sample_total_cpu(&mut self) -> f32 {
            let (mut idle, mut kernel, mut user) =
                (FileTime::default(), FileTime::default(), FileTime::default());
            let ok = unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) };
            if ok == 0 {
                return 0.0;
            }
            let i = idle.to_u64();
            let k = kernel.to_u64();
            let u = user.to_u64();
            if !self.has_prev {
                self.prev_idle = i;
                self.prev_kernel = k;
                self.prev_user = u;
                self.has_prev = true;
                return 0.0;
            }
            let di = i.saturating_sub(self.prev_idle);
            let dk = k.saturating_sub(self.prev_kernel);
            let du = u.saturating_sub(self.prev_user);
            self.prev_idle = i;
            self.prev_kernel = k;
            self.prev_user = u;
            let total = dk.saturating_add(du);
            if total == 0 {
                return 0.0;
            }
            let busy = total.saturating_sub(di);
            ((busy as f64 / total as f64) * 100.0).clamp(0.0, 100.0) as f32
        }

        fn sample_pid(&mut self, pid: u32) -> (f32, f32) {
            use windows_sys::Win32::Foundation::CloseHandle;
            use windows_sys::Win32::System::Threading::{
                OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
            };
            let h = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
            if h.is_null() {
                return (0.0, 0.0);
            }
            let mut c = FileTime::default();
            let mut e = FileTime::default();
            let mut k = FileTime::default();
            let mut u = FileTime::default();
            let mut cpu_pct = 0.0f32;
            if unsafe { GetProcessTimes(h as _, &mut c, &mut e, &mut k, &mut u) } != 0 {
                let proc_100ns = k.to_u64().saturating_add(u.to_u64());
                let now = Instant::now();
                if let Some((prev_t, prev_inst)) = self.pid_prev.get(&pid) {
                    let dt_100ns = now.duration_since(*prev_inst).as_secs_f64() * 10_000_000.0;
                    if dt_100ns > 1000.0 {
                        let dproc = proc_100ns.saturating_sub(*prev_t) as f64;
                        cpu_pct = ((dproc / dt_100ns / self.num_cpus as f64) * 100.0)
                            .clamp(0.0, 100.0) as f32;
                    }
                }
                self.pid_prev.insert(pid, (proc_100ns, now));
            }

            let mut mem = ProcessMemoryCounters {
                cb: std::mem::size_of::<ProcessMemoryCounters>() as u32,
                ..Default::default()
            };
            let mut ram_mb = 0.0f32;
            if unsafe { K32GetProcessMemoryInfo(h as _, &mut mem, mem.cb) } != 0 {
                ram_mb = (mem.working_set_size as f64 / (1024.0 * 1024.0)) as f32;
            }
            unsafe {
                CloseHandle(h);
            }
            (cpu_pct, ram_mb)
        }

        fn prune(&mut self, active_pids: &[u32]) {
            self.pid_prev.retain(|p, _| active_pids.contains(p));
        }
    }

    pub(super) fn sample_system_ram() -> (f32, f32, f32) {
        use windows_sys::Win32::System::SystemInformation::{
            GlobalMemoryStatusEx, MEMORYSTATUSEX,
        };
        let mut ms = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            dwMemoryLoad: 0,
            ullTotalPhys: 0,
            ullAvailPhys: 0,
            ullTotalPageFile: 0,
            ullAvailPageFile: 0,
            ullTotalVirtual: 0,
            ullAvailVirtual: 0,
            ullAvailExtendedVirtual: 0,
        };
        if unsafe { GlobalMemoryStatusEx(&mut ms) } != 0 && ms.ullTotalPhys > 0 {
            let total_gb = ms.ullTotalPhys as f64 / (1024.0 * 1024.0 * 1024.0);
            let used_gb = ms.ullTotalPhys.saturating_sub(ms.ullAvailPhys) as f64
                / (1024.0 * 1024.0 * 1024.0);
            let pct = (used_gb / total_gb * 100.0).clamp(0.0, 100.0);
            (used_gb as f32, total_gb as f32, pct as f32)
        } else {
            (0.0, 0.0, 0.0)
        }
    }

    // =========================================================================
    // AMD ADL (atiadlxx.dll) - Verified live on RX 6600, ZERO admin required!
    // =========================================================================

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct AdlSingleSensorData {
        supported: i32,
        value: i32,
    }

    #[repr(C)]
    struct AdlPmLogDataOutput {
        size: i32,
        sensors: [AdlSingleSensorData; 256],
    }

    type AdlAllocFn = unsafe extern "C" fn(i32) -> *mut c_void;
    type Adl2CreateFn = unsafe extern "C" fn(AdlAllocFn, i32, *mut *mut c_void) -> i32;
    type Adl2DestroyFn = unsafe extern "C" fn(*mut c_void) -> i32;
    type Adl2NumAdaptersFn = unsafe extern "C" fn(*mut c_void, *mut i32) -> i32;
    type Adl2QueryPmLogFn =
        unsafe extern "C" fn(*mut c_void, i32, *mut AdlPmLogDataOutput) -> i32;

    // C-compatible heap allocator required by ADL2_Main_Control_Create
    unsafe extern "C" fn adl_malloc(size: i32) -> *mut c_void {
        use windows_sys::Win32::System::Memory::{GetProcessHeap, HeapAlloc};
        if size <= 0 {
            return ptr::null_mut();
        }
        HeapAlloc(GetProcessHeap(), 0x0000_0008, size as usize)
    }

    struct AmdAdlProbe {
        hmod: windows::Win32::Foundation::HMODULE,
        ctx: *mut c_void,
        adapter_idx: i32,
        query_pm_log: Adl2QueryPmLogFn,
        destroy_fn: Adl2DestroyFn,
    }

    impl AmdAdlProbe {
        fn try_init() -> Option<Self> {
            unsafe {
                let w = to_wide("atiadlxx.dll");
                let hmod = LoadLibraryW(PCWSTR(w.as_ptr())).ok()?;
                let create_p = GetProcAddress(hmod, windows::core::s!("ADL2_Main_Control_Create"));
                let destroy_p =
                    GetProcAddress(hmod, windows::core::s!("ADL2_Main_Control_Destroy"));
                let num_p =
                    GetProcAddress(hmod, windows::core::s!("ADL2_Adapter_NumberOfAdapters_Get"));
                let pm_p =
                    GetProcAddress(hmod, windows::core::s!("ADL2_New_QueryPMLogData_Get"));

                let (Some(cp), Some(dp), Some(np), Some(pp)) = (create_p, destroy_p, num_p, pm_p)
                else {
                    let _ = FreeLibrary(hmod);
                    return None;
                };

                let create_fn: Adl2CreateFn = std::mem::transmute(cp);
                let destroy_fn: Adl2DestroyFn = std::mem::transmute(dp);
                let num_fn: Adl2NumAdaptersFn = std::mem::transmute(np);
                let query_pm_log: Adl2QueryPmLogFn = std::mem::transmute(pp);

                let mut ctx: *mut c_void = ptr::null_mut();
                if create_fn(adl_malloc, 1, &mut ctx) != 0 || ctx.is_null() {
                    let _ = FreeLibrary(hmod);
                    return None;
                }

                let mut num: i32 = 0;
                let _ = num_fn(ctx, &mut num);
                let max_idx = num.clamp(1, 16);
                let mut chosen = -1;
                let mut out = AdlPmLogDataOutput {
                    size: std::mem::size_of::<AdlPmLogDataOutput>() as i32,
                    sensors: [AdlSingleSensorData::default(); 256],
                };
                for idx in 0..max_idx {
                    out.size = std::mem::size_of::<AdlPmLogDataOutput>() as i32;
                    if query_pm_log(ctx, idx, &mut out) == 0
                        && (out.sensors[8].supported != 0 || out.sensors[19].supported != 0)
                    {
                        chosen = idx;
                        break;
                    }
                }
                if chosen < 0 {
                    let _ = destroy_fn(ctx);
                    let _ = FreeLibrary(hmod);
                    return None;
                }

                Some(Self {
                    hmod,
                    ctx,
                    adapter_idx: chosen,
                    query_pm_log,
                    destroy_fn,
                })
            }
        }

        fn sample(&self) -> (Option<f32>, Option<f32>, Option<f32>, Option<f32>, Option<f32>, Option<f32>, Option<f32>) {
            let mut out = AdlPmLogDataOutput {
                size: std::mem::size_of::<AdlPmLogDataOutput>() as i32,
                sensors: [AdlSingleSensorData::default(); 256],
            };
            let rc = unsafe { (self.query_pm_log)(self.ctx, self.adapter_idx, &mut out) };
            if rc != 0 {
                return (None, None, None, None, None, None, None);
            }
            // Verified indices on AMD RDNA2/RDNA3 (RX 6600):
            // 1 = GFX Clock MHz, 2 = MEM Clock MHz, 8 = Edge Temp (°C), 15 = Fan %, 19 = GFX Activity (%), 23 = GFX Power (W), 27 = Hotspot Temp (°C)
            let gfx_clk = if out.sensors[1].supported != 0 && out.sensors[1].value > 0 {
                Some(out.sensors[1].value as f32)
            } else {
                None
            };
            let mem_clk = if out.sensors[2].supported != 0 && out.sensors[2].value > 0 {
                Some(out.sensors[2].value as f32)
            } else {
                None
            };
            let temp = if out.sensors[8].supported != 0 && out.sensors[8].value > 0 {
                Some(out.sensors[8].value as f32)
            } else {
                None
            };
            let fan_pct = if out.sensors[15].supported != 0 && out.sensors[15].value >= 0 {
                Some((out.sensors[15].value as f32).clamp(0.0, 100.0))
            } else {
                None
            };
            let hotspot = if out.sensors[27].supported != 0 && out.sensors[27].value > 0 {
                Some(out.sensors[27].value as f32)
            } else {
                None
            };
            let load = if out.sensors[19].supported != 0 {
                Some((out.sensors[19].value as f32).clamp(0.0, 100.0))
            } else {
                None
            };
            let power = if out.sensors[23].supported != 0 && out.sensors[23].value >= 0 {
                Some(out.sensors[23].value as f32)
            } else {
                None
            };
            (load, temp, hotspot, power, gfx_clk, mem_clk, fan_pct)
        }
    }

    impl Drop for AmdAdlProbe {
        fn drop(&mut self) {
            unsafe {
                let _ = (self.destroy_fn)(self.ctx);
                let _ = FreeLibrary(self.hmod);
            }
        }
    }

    // =========================================================================
    // NVIDIA NVML (nvml.dll) - ZERO admin required!
    // =========================================================================

    #[repr(C)]
    #[derive(Default)]
    struct NvmlUtilization {
        gpu: u32,
        memory: u32,
    }

    type NvmlInitFn = unsafe extern "C" fn() -> i32;
    type NvmlShutdownFn = unsafe extern "C" fn() -> i32;
    type NvmlGetHandleFn = unsafe extern "C" fn(u32, *mut *mut c_void) -> i32;
    type NvmlGetUtilFn = unsafe extern "C" fn(*mut c_void, *mut NvmlUtilization) -> i32;
    type NvmlGetTempFn = unsafe extern "C" fn(*mut c_void, u32, *mut u32) -> i32;
    type NvmlGetPowerFn = unsafe extern "C" fn(*mut c_void, *mut u32) -> i32;

    struct NvmlProbe {
        hmod: windows::Win32::Foundation::HMODULE,
        device: *mut c_void,
        util_fn: NvmlGetUtilFn,
        temp_fn: NvmlGetTempFn,
        power_fn: Option<NvmlGetPowerFn>,
        shutdown_fn: NvmlShutdownFn,
    }

    impl NvmlProbe {
        fn try_init() -> Option<Self> {
            unsafe {
                let candidates = [
                    "nvml.dll",
                    r"C:\Windows\System32\nvml.dll",
                    r"C:\Program Files\NVIDIA Corporation\NVSMI\nvml.dll",
                ];
                let mut hmod_opt = None;
                for c in candidates {
                    let w = to_wide(c);
                    if let Ok(h) = LoadLibraryW(PCWSTR(w.as_ptr())) {
                        hmod_opt = Some(h);
                        break;
                    }
                }
                let hmod = hmod_opt?;
                let init_p = GetProcAddress(hmod, windows::core::s!("nvmlInit_v2"))
                    .or_else(|| GetProcAddress(hmod, windows::core::s!("nvmlInit")));
                let shut_p = GetProcAddress(hmod, windows::core::s!("nvmlShutdown"));
                let dev_p = GetProcAddress(hmod, windows::core::s!("nvmlDeviceGetHandleByIndex_v2"))
                    .or_else(|| GetProcAddress(hmod, windows::core::s!("nvmlDeviceGetHandleByIndex")));
                let util_p = GetProcAddress(hmod, windows::core::s!("nvmlDeviceGetUtilizationRates"));
                let temp_p = GetProcAddress(hmod, windows::core::s!("nvmlDeviceGetTemperature"));
                let pow_p = GetProcAddress(hmod, windows::core::s!("nvmlDeviceGetPowerUsage"));

                let (Some(ip), Some(sp), Some(dp), Some(up), Some(tp)) =
                    (init_p, shut_p, dev_p, util_p, temp_p)
                else {
                    let _ = FreeLibrary(hmod);
                    return None;
                };

                let init_fn: NvmlInitFn = std::mem::transmute(ip);
                let shutdown_fn: NvmlShutdownFn = std::mem::transmute(sp);
                let dev_fn: NvmlGetHandleFn = std::mem::transmute(dp);
                let util_fn: NvmlGetUtilFn = std::mem::transmute(up);
                let temp_fn: NvmlGetTempFn = std::mem::transmute(tp);
                let power_fn: Option<NvmlGetPowerFn> = pow_p.map(|p| std::mem::transmute(p));

                if init_fn() != 0 {
                    let _ = FreeLibrary(hmod);
                    return None;
                }
                let mut device: *mut c_void = ptr::null_mut();
                if dev_fn(0, &mut device) != 0 || device.is_null() {
                    let _ = shutdown_fn();
                    let _ = FreeLibrary(hmod);
                    return None;
                }
                Some(Self {
                    hmod,
                    device,
                    util_fn,
                    temp_fn,
                    power_fn,
                    shutdown_fn,
                })
            }
        }

        fn sample(&self) -> (Option<f32>, Option<f32>, Option<f32>) {
            let mut util = NvmlUtilization::default();
            let load = if unsafe { (self.util_fn)(self.device, &mut util) } == 0 {
                Some((util.gpu as f32).clamp(0.0, 100.0))
            } else {
                None
            };
            let mut temp_u: u32 = 0;
            let temp = if unsafe { (self.temp_fn)(self.device, 0, &mut temp_u) } == 0
                && temp_u > 0
            {
                Some(temp_u as f32)
            } else {
                None
            };
            let mut mw: u32 = 0;
            let power = self.power_fn.and_then(|f| {
                if unsafe { f(self.device, &mut mw) } == 0 {
                    Some(mw as f32 / 1000.0)
                } else {
                    None
                }
            });
            (load, temp, power)
        }
    }

    impl Drop for NvmlProbe {
        fn drop(&mut self) {
            unsafe {
                let _ = (self.shutdown_fn)();
                let _ = FreeLibrary(self.hmod);
            }
        }
    }

    // =========================================================================
    // Universal PDH GPU Engine % (total + per-PID) & Thermal Zone Fallback
    // =========================================================================

    #[repr(C)]
    struct PdhFmtCounterValueDouble {
        cstatus: u32,
        _pad: u32,
        double_val: f64,
    }

    #[repr(C)]
    struct PdhFmtCounterValueItemW {
        sz_name: *const u16,
        fmt_value: PdhFmtCounterValueDouble,
    }

    type PdhOpenQueryWFn = unsafe extern "system" fn(*const u16, usize, *mut *mut c_void) -> u32;
    type PdhAddEnglishCounterWFn =
        unsafe extern "system" fn(*mut c_void, *const u16, usize, *mut *mut c_void) -> u32;
    type PdhCollectQueryDataFn = unsafe extern "system" fn(*mut c_void) -> u32;
    type PdhGetFmtArrayWFn = unsafe extern "system" fn(
        *mut c_void,
        u32,
        *mut u32,
        *mut u32,
        *mut PdhFmtCounterValueItemW,
    ) -> u32;
    type PdhCloseQueryFn = unsafe extern "system" fn(*mut c_void) -> u32;

    const PDH_FMT_DOUBLE: u32 = 0x0000_0200;
    const PDH_MORE_DATA: u32 = 0x8000_07D2;

    type PdhGetFmtValFn =
        unsafe extern "system" fn(*mut c_void, u32, *mut u32, *mut PdhFmtCounterValueDouble) -> u32;

    struct PdhProbe {
        hmod: windows::Win32::Foundation::HMODULE,
        query: *mut c_void,
        gpu_counter: *mut c_void,
        thermal_counter: *mut c_void,
        disk_counter: *mut c_void,
        dpc_counter: *mut c_void,
        isr_counter: *mut c_void,
        collect_fn: PdhCollectQueryDataFn,
        array_fn: PdhGetFmtArrayWFn,
        val_fn: Option<PdhGetFmtValFn>,
        close_fn: PdhCloseQueryFn,
        primed: bool,
    }

    impl PdhProbe {
        fn try_init() -> Option<Self> {
            unsafe {
                let w = to_wide("pdh.dll");
                let hmod = LoadLibraryW(PCWSTR(w.as_ptr())).ok()?;
                let open_p = GetProcAddress(hmod, windows::core::s!("PdhOpenQueryW"));
                let add_p = GetProcAddress(hmod, windows::core::s!("PdhAddEnglishCounterW"));
                let col_p = GetProcAddress(hmod, windows::core::s!("PdhCollectQueryData"));
                let arr_p =
                    GetProcAddress(hmod, windows::core::s!("PdhGetFormattedCounterArrayW"));
                let val_p =
                    GetProcAddress(hmod, windows::core::s!("PdhGetFormattedCounterValue"));
                let cls_p = GetProcAddress(hmod, windows::core::s!("PdhCloseQuery"));
                let (Some(op), Some(ap), Some(cp), Some(rp), Some(xp)) =
                    (open_p, add_p, col_p, arr_p, cls_p)
                else {
                    let _ = FreeLibrary(hmod);
                    return None;
                };
                let open_fn: PdhOpenQueryWFn = std::mem::transmute(op);
                let add_fn: PdhAddEnglishCounterWFn = std::mem::transmute(ap);
                let collect_fn: PdhCollectQueryDataFn = std::mem::transmute(cp);
                let array_fn: PdhGetFmtArrayWFn = std::mem::transmute(rp);
                let val_fn: Option<PdhGetFmtValFn> = val_p.map(|p| std::mem::transmute(p));
                let close_fn: PdhCloseQueryFn = std::mem::transmute(xp);

                let mut query: *mut c_void = ptr::null_mut();
                if open_fn(ptr::null(), 0, &mut query) != 0 || query.is_null() {
                    let _ = FreeLibrary(hmod);
                    return None;
                }

                let mut gpu_counter: *mut c_void = ptr::null_mut();
                let gpu_path = to_wide(r"\GPU Engine(*)\Utilization Percentage");
                let _ = add_fn(query, gpu_path.as_ptr(), 0, &mut gpu_counter);

                let mut thermal_counter: *mut c_void = ptr::null_mut();
                let th_path = to_wide(r"\Thermal Zone Information(*)\High Precision Temperature");
                let _ = add_fn(query, th_path.as_ptr(), 0, &mut thermal_counter);

                let mut disk_counter: *mut c_void = ptr::null_mut();
                let dk_path = to_wide(r"\PhysicalDisk(_Total)\% Disk Time");
                let _ = add_fn(query, dk_path.as_ptr(), 0, &mut disk_counter);

                let mut dpc_counter: *mut c_void = ptr::null_mut();
                let dpc_path = to_wide(r"\Processor(_Total)\% DPC Time");
                let _ = add_fn(query, dpc_path.as_ptr(), 0, &mut dpc_counter);

                let mut isr_counter: *mut c_void = ptr::null_mut();
                let isr_path = to_wide(r"\Processor(_Total)\% Interrupt Time");
                let _ = add_fn(query, isr_path.as_ptr(), 0, &mut isr_counter);

                let _ = collect_fn(query);
                Some(Self {
                    hmod,
                    query,
                    gpu_counter,
                    thermal_counter,
                    disk_counter,
                    dpc_counter,
                    isr_counter,
                    collect_fn,
                    array_fn,
                    val_fn,
                    close_fn,
                    primed: false,
                })
            }
        }

        unsafe fn read_scalar(&self, counter: *mut c_void) -> Option<f32> {
            let f = self.val_fn?;
            if counter.is_null() {
                return None;
            }
            let mut val = PdhFmtCounterValueDouble {
                cstatus: 0,
                _pad: 0,
                double_val: 0.0,
            };
            if f(counter, PDH_FMT_DOUBLE, ptr::null_mut(), &mut val) == 0
                && val.cstatus == 0
                && val.double_val.is_finite()
            {
                Some(val.double_val as f32)
            } else {
                None
            }
        }

        fn sample(&mut self) -> (Option<f32>, HashMap<u32, f32>, Option<f32>, Option<f32>, Option<f32>) {
            let mut per_pid: HashMap<u32, f32> = HashMap::new();
            unsafe {
                if (self.collect_fn)(self.query) != 0 {
                    return (None, per_pid, None, None, None);
                }
                if !self.primed {
                    self.primed = true;
                    return (None, per_pid, None, None, None);
                }

                let mut total_gpu = 0.0f64;
                let mut got_gpu = false;
                if !self.gpu_counter.is_null() {
                    let mut buf_size: u32 = 0;
                    let mut count: u32 = 0;
                    let st = (self.array_fn)(
                        self.gpu_counter,
                        PDH_FMT_DOUBLE,
                        &mut buf_size,
                        &mut count,
                        ptr::null_mut(),
                    );
                    if st == PDH_MORE_DATA && buf_size > 0 && count > 0 {
                        let mut raw = vec![0u8; buf_size as usize];
                        let items_ptr = raw.as_mut_ptr() as *mut PdhFmtCounterValueItemW;
                        if (self.array_fn)(
                            self.gpu_counter,
                            PDH_FMT_DOUBLE,
                            &mut buf_size,
                            &mut count,
                            items_ptr,
                        ) == 0
                        {
                            got_gpu = true;
                            for i in 0..(count as usize) {
                                let item = &*items_ptr.add(i);
                                if item.fmt_value.cstatus == 0 {
                                    let v = item.fmt_value.double_val;
                                    if v > 0.0 && v.is_finite() {
                                        total_gpu += v;
                                        if !item.sz_name.is_null() {
                                            if let Some(pid) = parse_pid_from_wide(item.sz_name) {
                                                *per_pid.entry(pid).or_insert(0.0) += v as f32;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                for val in per_pid.values_mut() {
                    *val = val.clamp(0.0, 100.0);
                }

                let mut acpi_temp: Option<f32> = None;
                if !self.thermal_counter.is_null() {
                    let mut buf_size: u32 = 0;
                    let mut count: u32 = 0;
                    let st = (self.array_fn)(
                        self.thermal_counter,
                        PDH_FMT_DOUBLE,
                        &mut buf_size,
                        &mut count,
                        ptr::null_mut(),
                    );
                    if st == PDH_MORE_DATA && buf_size > 0 && count > 0 {
                        let mut raw = vec![0u8; buf_size as usize];
                        let items_ptr = raw.as_mut_ptr() as *mut PdhFmtCounterValueItemW;
                        if (self.array_fn)(
                            self.thermal_counter,
                            PDH_FMT_DOUBLE,
                            &mut buf_size,
                            &mut count,
                            items_ptr,
                        ) == 0
                        {
                            let mut best: Option<f32> = None;
                            for i in 0..(count as usize) {
                                let item = &*items_ptr.add(i);
                                if item.fmt_value.cstatus == 0 {
                                    let raw_k10 = item.fmt_value.double_val;
                                    // Filter out bogus desktop motherboard 290K (2900 dK = 16.85C) dummy zones
                                    if (raw_k10 - 2900.0).abs() < 15.0 || raw_k10 < 2960.0 {
                                        continue;
                                    }
                                    let c = (raw_k10 / 10.0 - 273.15) as f32;
                                    if (24.0..=115.0).contains(&c) {
                                        best = Some(best.map_or(c, |b| b.max(c)));
                                    }
                                }
                            }
                            acpi_temp = best;
                        }
                    }
                }

                let total_opt = if got_gpu {
                    Some((total_gpu as f32).clamp(0.0, 100.0))
                } else {
                    None
                };
                let disk_pct = self.read_scalar(self.disk_counter).map(|v| v.clamp(0.0, 100.0));
                let dpc = self.read_scalar(self.dpc_counter);
                let isr = self.read_scalar(self.isr_counter);
                let dpc_total = match (dpc, isr) {
                    (Some(a), Some(b)) => Some((a + b).clamp(0.0, 100.0)),
                    (Some(a), None) => Some(a.clamp(0.0, 100.0)),
                    (None, Some(b)) => Some(b.clamp(0.0, 100.0)),
                    (None, None) => None,
                };
                (total_opt, per_pid, acpi_temp, disk_pct, dpc_total)
            }
        }
    }

    impl Drop for PdhProbe {
        fn drop(&mut self) {
            unsafe {
                let _ = (self.close_fn)(self.query);
                let _ = FreeLibrary(self.hmod);
            }
        }
    }

    unsafe fn parse_pid_from_wide(ptr: *const u16) -> Option<u32> {
        // Instance format: "pid_1234_luid_0x..."
        let mut len = 0usize;
        while len < 160 && *ptr.add(len) != 0 {
            len += 1;
        }
        let s = String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len));
        let rest = s.strip_prefix("pid_")?;
        let end = rest.find('_').unwrap_or(rest.len());
        rest[..end].parse::<u32>().ok()
    }

    // =========================================================================
    // CPU Temperature: Tier 1 HWiNFO Shared Memory + Tier 2 LibreHardwareMonitor (Admin)
    // =========================================================================

    #[repr(C, packed)]
    struct HwInfoHeader {
        signature: u32,
        version: u32,
        revision: u32,
        poll_time: i64,
        offset_of_sensor_section: u32,
        size_of_sensor_element: u32,
        num_sensor_elements: u32,
        offset_of_reading_section: u32,
        size_of_reading_element: u32,
        num_reading_elements: u32,
    }

    #[repr(C, packed)]
    struct HwInfoReading {
        reading_type: u32, // 1 = Temp
        sensor_index: u32,
        reading_id: u32,
        label_orig: [u8; 128],
        label_user: [u8; 128],
        unit: [u8; 16],
        value: f64,
        value_min: f64,
        value_max: f64,
        value_avg: f64,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn OpenFileMappingW(
            desired_access: u32,
            inherit_handle: i32,
            name: *const u16,
        ) -> *mut c_void;
        fn MapViewOfFile(
            file_mapping: *mut c_void,
            desired_access: u32,
            offset_hi: u32,
            offset_lo: u32,
            bytes_to_map: usize,
        ) -> *const c_void;
        fn UnmapViewOfFile(base: *const c_void) -> i32;
    }

    fn read_hwinfo_cpu_temp() -> Option<f32> {
        use windows_sys::Win32::Foundation::CloseHandle;
        const FILE_MAP_READ: u32 = 0x0004;
        let name = to_wide(r"Global\HWiNFO_SENS_SM2");
        unsafe {
            let hmap = OpenFileMappingW(FILE_MAP_READ, 0, name.as_ptr());
            if hmap.is_null() {
                return None;
            }
            let view = MapViewOfFile(hmap, FILE_MAP_READ, 0, 0, 0);
            if view.is_null() {
                CloseHandle(hmap as _);
                return None;
            }
            let hdr = ptr::read_unaligned(view as *const HwInfoHeader);
            let mut best: Option<(i32, f32)> = None;
            if hdr.num_reading_elements > 0
                && hdr.num_reading_elements < 4096
                && hdr.size_of_reading_element as usize >= std::mem::size_of::<HwInfoReading>()
            {
                let base = (view as *const u8).add(hdr.offset_of_reading_section as usize);
                for i in 0..hdr.num_reading_elements {
                    let r = ptr::read_unaligned(
                        base.add((i * hdr.size_of_reading_element) as usize)
                            as *const HwInfoReading,
                    );
                    if r.reading_type != 1 {
                        continue;
                    }
                    let val = r.value as f32;
                    if !(15.0..=115.0).contains(&val) {
                        continue;
                    }
                    let lbl = c_bytes_to_str(&r.label_orig).to_ascii_lowercase();
                    let score = if lbl.contains("tctl/tdie") || lbl.contains("cpu package") {
                        100
                    } else if lbl.contains("cpu (tctl") || lbl.contains("cpu die") {
                        90
                    } else if lbl.contains("core max") || lbl.contains("cpu temp") {
                        75
                    } else {
                        0
                    };
                    if score > 0 && best.map_or(true, |(bs, _)| score > bs) {
                        best = Some((score, val));
                    }
                }
            }
            UnmapViewOfFile(view);
            CloseHandle(hmap as _);
            best.map(|(_, v)| v)
        }
    }

    fn c_bytes_to_str(bytes: &[u8]) -> String {
        let len = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
        CStr::from_bytes_with_nul(&[&bytes[..len], &[0]].concat())
            .ok()
            .and_then(|c| c.to_str().ok())
            .unwrap_or("")
            .to_string()
    }

    #[derive(Debug, Clone, Default, Deserialize)]
    struct LhmBridgePacket {
        cpu_temp: Option<f32>,
        cpu_load: Option<f32>,
        cpu_max_core: Option<f32>,
        cpu_clock_avg: Option<f32>,
        cpu_clock_max: Option<f32>,
        cpu_power: Option<f32>,
        cpu_voltage: Option<f32>,
        gpu_load: Option<f32>,
        gpu_temp: Option<f32>,
        gpu_hotspot: Option<f32>,
        gpu_clock: Option<f32>,
        gpu_mem_clock: Option<f32>,
        gpu_power: Option<f32>,
        gpu_voltage: Option<f32>,
        gpu_fan_pct: Option<f32>,
        gpu_fan_rpm: Option<f32>,
        vram_used_gb: Option<f32>,
        vram_total_gb: Option<f32>,
        vram_pct: Option<f32>,
        vram_temp: Option<f32>,
        disk_load: Option<f32>,
        disk_temp: Option<f32>,
        mobo_temp: Option<f32>,
        net_down_mbps: Option<f32>,
        net_up_mbps: Option<f32>,
        #[serde(default)]
        all: Vec<LiveHardwareSensor>,
    }

    fn find_sensor_bridge_exe() -> Option<PathBuf> {
        let mut candidates: Vec<PathBuf> = Vec::new();
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join("RbxMultiSensors").join("RbxMultiSensors.exe"));
                candidates.push(dir.join("RbxMultiSensors.exe"));
                if let Some(parent) = dir.parent().and_then(|p| p.parent()) {
                    candidates.push(
                        parent
                            .join("sensor_bridge")
                            .join("out")
                            .join("RbxMultiSensors.exe"),
                    );
                }
            }
        }
        candidates.into_iter().find(|p| p.is_file())
    }

    /// Compiled .NET 8 LibreHardwareMonitorLib + PawnIO sidecar bridge (reads CPU Temp, Clocks, Power, VRAM, Fans, Disk, Mobo, Net).
    struct LhmBridgeWorker {
        latest: Arc<Mutex<Option<LhmBridgePacket>>>,
        stop_flag: Arc<AtomicBool>,
        alive: Arc<AtomicBool>,
        child: Option<Child>,
    }

    impl LhmBridgeWorker {
        fn try_start() -> Option<Self> {
            let exe = find_sensor_bridge_exe()?;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            let mut child = Command::new(&exe)
                .creation_flags(CREATE_NO_WINDOW)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .ok()?;

            let stdout = child.stdout.take()?;
            let latest = Arc::new(Mutex::new(None));
            let stop_flag = Arc::new(AtomicBool::new(false));
            let alive = Arc::new(AtomicBool::new(true));
            let latest_bg = Arc::clone(&latest);
            let stop_bg = Arc::clone(&stop_flag);
            let alive_bg = Arc::clone(&alive);

            std::thread::Builder::new()
                .name("rbx-lhm-bridge".to_string())
                .spawn(move || {
                    let reader = BufReader::new(stdout);
                    for line in reader.lines().map_while(Result::ok) {
                        if stop_bg.load(Ordering::Relaxed) {
                            break;
                        }
                        let trimmed = line.trim();
                        if trimmed.starts_with('{') {
                            if let Ok(pkt) = serde_json::from_str::<LhmBridgePacket>(trimmed) {
                                if let Ok(mut g) = latest_bg.lock() {
                                    *g = Some(pkt);
                                }
                            }
                        }
                    }
                    alive_bg.store(false, Ordering::Relaxed);
                })
                .ok()?;

            Some(Self {
                latest,
                stop_flag,
                alive,
                child: Some(child),
            })
        }

        fn is_alive(&self) -> bool {
            self.alive.load(Ordering::Relaxed)
        }

        fn read(&self) -> Option<LhmBridgePacket> {
            self.latest.lock().ok().and_then(|g| g.clone())
        }
    }

    impl Drop for LhmBridgeWorker {
        fn drop(&mut self) {
            self.stop_flag.store(true, Ordering::Relaxed);
            if let Some(mut c) = self.child.take() {
                let _ = c.kill();
                let _ = c.wait();
            }
        }
    }

    // =========================================================================
    // Native Windows ETW Present Frame Capture (DXGI + D3D9) — Hyperion Safe!
    // Exact Rust port of HyperCore-Beta/Telemetry/FrameCapture.cs
    // =========================================================================

    const ETW_SESSION_NAME: &str = "RbxMultiPerfEtwSession";

    #[repr(C)]
    #[derive(Clone, Copy, PartialEq, Eq)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    // DXGI: {CA11C036-0102-4A2D-A6AD-F03CFED5D3C9}
    const DXGI_GUID: Guid = Guid {
        data1: 0xCA11_C036,
        data2: 0x0102,
        data3: 0x4A2D,
        data4: [0xA6, 0xAD, 0xF0, 0x3C, 0xFE, 0xD5, 0xD3, 0xC9],
    };

    // D3D9: {783ACA0A-790E-4D7F-8451-AA850511C6B9}
    const D3D9_GUID: Guid = Guid {
        data1: 0x783A_CA0A,
        data2: 0x790E,
        data3: 0x4D7F,
        data4: [0x84, 0x51, 0xAA, 0x85, 0x05, 0x11, 0xC6, 0xB9],
    };

    #[repr(C)]
    struct WnodeHeader {
        buffer_size: u32,
        provider_id: u32,
        historical_context: u64,
        timestamp: i64,
        guid: Guid,
        client_context: u32,
        flags: u32,
    }

    #[repr(C)]
    struct EventTraceProperties {
        wnode: WnodeHeader,
        buffer_size: u32,
        minimum_buffers: u32,
        maximum_buffers: u32,
        maximum_file_size: u32,
        log_file_mode: u32,
        flush_timer: u32,
        enable_flags: u32,
        age_limit: i32,
        number_of_buffers: u32,
        free_buffers: u32,
        events_lost: u32,
        buffers_written: u32,
        log_buffers_lost: u32,
        real_time_buffers_lost: u32,
        logger_thread_id: *mut c_void,
        log_file_name_offset: u32,
        logger_name_offset: u32,
    }

    #[repr(C)]
    struct EventDescriptor {
        id: u16,
        version: u8,
        channel: u8,
        level: u8,
        opcode: u8,
        task: u16,
        keyword: u64,
    }

    #[repr(C)]
    struct EventHeader {
        size: u16,
        header_type: u16,
        flags: u16,
        event_property: u16,
        thread_id: u32,
        process_id: u32,
        timestamp: i64,
        provider_id: Guid,
        event_descriptor: EventDescriptor,
        kernel_time: u32,
        user_time: u32,
        activity_id: Guid,
    }

    #[repr(C)]
    struct EventRecord {
        event_header: EventHeader,
        // remaining fields unneeded
    }

    #[repr(C)]
    struct EventTraceLogfileW {
        log_file_name: *const u16,
        logger_name: *const u16,
        current_time: i64,
        buffers_read: u32,
        log_file_mode: u32, // union ProcessTraceMode
        current_event: [u8; 88],
        logfile_header: [u8; 280],
        buffer_callback: *const c_void,
        buffer_size: u32,
        filled: u32,
        events_lost: u32,
        event_record_callback: Option<unsafe extern "system" fn(*const EventRecord)>,
        is_kernel_trace: u32,
        context: *mut c_void,
    }

    #[link(name = "advapi32")]
    extern "system" {
        fn StartTraceW(
            trace_handle: *mut u64,
            instance_name: *const u16,
            properties: *mut EventTraceProperties,
        ) -> u32;
        fn ControlTraceW(
            trace_handle: u64,
            instance_name: *const u16,
            properties: *mut EventTraceProperties,
            control_code: u32,
        ) -> u32;
        fn EnableTraceEx2(
            trace_handle: u64,
            provider_id: *const Guid,
            control_code: u32,
            level: u8,
            match_any_keyword: u64,
            match_all_keyword: u64,
            timeout: u32,
            enable_parameters: *const c_void,
        ) -> u32;
        fn OpenTraceW(logfile: *mut EventTraceLogfileW) -> u64;
        fn ProcessTrace(
            handle_array: *const u64,
            handle_count: u32,
            start_time: *const c_void,
            end_time: *const c_void,
        ) -> u32;
        fn CloseTrace(trace_handle: u64) -> u32;
    }

    struct EtwFrameStore {
        frames: HashMap<u32, VecDeque<(Instant, i64)>>,
        tracked_pids: Vec<u32>,
    }

    static ETW_STORE: OnceLock<Mutex<EtwFrameStore>> = OnceLock::new();
    static ETW_RUNNING: AtomicBool = AtomicBool::new(false);

    fn etw_store() -> &'static Mutex<EtwFrameStore> {
        ETW_STORE.get_or_init(|| {
            Mutex::new(EtwFrameStore {
                frames: HashMap::new(),
                tracked_pids: Vec::new(),
            })
        })
    }

    unsafe extern "system" fn etw_event_callback(record: *const EventRecord) {
        if record.is_null() {
            return;
        }
        let hdr = &(*record).event_header;
        let is_present = (hdr.provider_id == DXGI_GUID && hdr.event_descriptor.id == 42)
            || (hdr.provider_id == D3D9_GUID && hdr.event_descriptor.id == 1);
        if !is_present {
            return;
        }
        let pid = hdr.process_id;
        let qpc_ts = hdr.timestamp;
        if let Ok(mut store) = etw_store().try_lock() {
            if !store.tracked_pids.is_empty() && !store.tracked_pids.contains(&pid) {
                return;
            }
            let now = Instant::now();
            let q = store.frames.entry(pid).or_default();
            q.push_back((now, qpc_ts));
            while q.len() > 600 {
                q.pop_front();
            }
        }
    }

    fn make_etw_props_buf(name: &str) -> (Vec<u8>, Vec<u16>) {
        let name_w = to_wide(name);
        let props_size = std::mem::size_of::<EventTraceProperties>();
        let total = props_size + name_w.len() * 2 + 64;
        let mut buf = vec![0u8; total];
        unsafe {
            let p = &mut *(buf.as_mut_ptr() as *mut EventTraceProperties);
            p.wnode.buffer_size = total as u32;
            p.wnode.flags = 0x0002_0000; // WNODE_FLAG_TRACED_GUID
            p.wnode.client_context = 1; // QPC
            p.log_file_mode = 0x0000_0100; // EVENT_TRACE_REAL_TIME_MODE
            p.buffer_size = 64;
            p.minimum_buffers = 4;
            p.maximum_buffers = 16;
            p.flush_timer = 1;
            p.logger_name_offset = props_size as u32;
        }
        (buf, name_w)
    }

    pub fn stop_etw_session_now() {
        let (mut buf, name_w) = make_etw_props_buf(ETW_SESSION_NAME);
        unsafe {
            let _ = ControlTraceW(
                0,
                name_w.as_ptr(),
                buf.as_mut_ptr() as *mut EventTraceProperties,
                1, // EVENT_TRACE_CONTROL_STOP
            );
        }
        ETW_RUNNING.store(false, Ordering::Relaxed);
    }

    struct EtwSessionGuard {
        active: bool,
        status: String,
    }

    impl EtwSessionGuard {
        fn try_start() -> Self {
            stop_etw_session_now();
            let (mut buf, name_w) = make_etw_props_buf(ETW_SESSION_NAME);
            let mut session_handle: u64 = 0;
            let rc = unsafe {
                StartTraceW(
                    &mut session_handle,
                    name_w.as_ptr(),
                    buf.as_mut_ptr() as *mut EventTraceProperties,
                )
            };
            if rc != 0 {
                let status = if rc == 5 {
                    "Requer Admin (FPS em tempo real)".to_string()
                } else {
                    format!("ETW indisponível (cód. {})", rc)
                };
                return Self {
                    active: false,
                    status,
                };
            }

            const EVENT_CONTROL_CODE_ENABLE_PROVIDER: u32 = 1;
            const TRACE_LEVEL_INFORMATION: u8 = 4;
            unsafe {
                let _ = EnableTraceEx2(
                    session_handle,
                    &DXGI_GUID,
                    EVENT_CONTROL_CODE_ENABLE_PROVIDER,
                    TRACE_LEVEL_INFORMATION,
                    u64::MAX,
                    0,
                    0,
                    ptr::null(),
                );
                let _ = EnableTraceEx2(
                    session_handle,
                    &D3D9_GUID,
                    EVENT_CONTROL_CODE_ENABLE_PROVIDER,
                    TRACE_LEVEL_INFORMATION,
                    u64::MAX,
                    0,
                    0,
                    ptr::null(),
                );
            }

            ETW_RUNNING.store(true, Ordering::Relaxed);
            std::thread::Builder::new()
                .name("rbx-etw-fps".to_string())
                .spawn(move || {
                    let logger_w = to_wide(ETW_SESSION_NAME);
                    let mut lf: EventTraceLogfileW = unsafe { std::mem::zeroed() };
                    lf.logger_name = logger_w.as_ptr();
                    lf.log_file_mode = 0x0000_0100 | 0x1000_0000; // REAL_TIME | EVENT_RECORD
                    lf.event_record_callback = Some(etw_event_callback);
                    let trace_h = unsafe { OpenTraceW(&mut lf) };
                    const INVALID_PROCESSTRACE_HANDLE: u64 = u64::MAX;
                    if trace_h != INVALID_PROCESSTRACE_HANDLE && trace_h != 0 {
                        unsafe {
                            let _ = ProcessTrace(&trace_h, 1, ptr::null(), ptr::null());
                            let _ = CloseTrace(trace_h);
                        }
                    }
                    ETW_RUNNING.store(false, Ordering::Relaxed);
                })
                .ok();

            Self {
                active: true,
                status: "ETW Ativo (DXGI/D3D9 — seguro)".to_string(),
            }
        }

        fn compute_pid_fps(pid: u32) -> (Option<f32>, Option<f32>, Option<f32>, Vec<f32>) {
            let Ok(mut store) = etw_store().lock() else {
                return (None, None, None, Vec::new());
            };
            let Some(q) = store.frames.get_mut(&pid) else {
                return (None, None, None, Vec::new());
            };
            let now = Instant::now();
            while let Some(&(front_wall, _)) = q.front() {
                if now.duration_since(front_wall) > Duration::from_millis(1400) {
                    q.pop_front();
                } else {
                    break;
                }
            }
            if q.len() < 2 {
                return (None, None, None, Vec::new());
            }
            let freq = qpc_freq_hz();
            let first_qpc = q.front().unwrap().1;
            let last_qpc = q.back().unwrap().1;
            let span_sec = if last_qpc > first_qpc {
                ((last_qpc - first_qpc) as f64 / freq).clamp(0.10, 2.0) as f32
            } else {
                now.duration_since(q.front().unwrap().0)
                    .as_secs_f32()
                    .clamp(0.15, 1.4)
            };

            let mut dts: Vec<f32> = Vec::with_capacity(q.len());
            let mut prev_qpc: Option<i64> = None;
            for &(_, qpc) in q.iter() {
                if let Some(pq) = prev_qpc {
                    if qpc > pq {
                        let ms = ((qpc - pq) as f64 * 1000.0 / freq) as f32;
                        if (0.25..=250.0).contains(&ms) {
                            dts.push(ms);
                        }
                    }
                }
                prev_qpc = Some(qpc);
            }

            // Preserve chronological recent frametime waveform (last 48 real frame intervals)
            let recent_samples: Vec<f32> = if dts.len() > 48 {
                dts[dts.len() - 48..].to_vec()
            } else {
                dts.clone()
            };

            let fps = if !dts.is_empty() {
                let avg = dts.iter().sum::<f32>() / dts.len() as f32;
                (1000.0 / avg.max(0.5)).clamp(0.0, 999.0)
            } else {
                ((q.len() - 1) as f32 / span_sec).clamp(0.0, 999.0)
            };
            let avg_ms = if !dts.is_empty() {
                dts.iter().sum::<f32>() / dts.len() as f32
            } else {
                1000.0 / fps.max(1.0)
            };
            dts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let p99_idx =
                ((dts.len() as f32 * 0.99).floor() as usize).min(dts.len().saturating_sub(1));
            let p99_ms = dts.get(p99_idx).copied().unwrap_or(avg_ms).max(0.5);
            let low1 = (1000.0 / p99_ms).min(fps);
            (Some(fps), Some(avg_ms), Some(low1), recent_samples)
        }
    }

    impl Drop for EtwSessionGuard {
        fn drop(&mut self) {
            if self.active {
                stop_etw_session_now();
            }
        }
    }

    // =========================================================================
    // Telemetry Background Thread (Dormant when inactive -> ~0.0% idle CPU/GPU)
    // =========================================================================

    pub fn telemetry_thread_main(
        snapshot: Arc<Mutex<Arc<PerfSnapshot>>>,
        control: Arc<Mutex<MonitorControl>>,
    ) {
        let elevated = is_process_elevated();
        let cpu_name = read_cpu_name();
        let gpu_name = read_gpu_name();

        let mut cpu_tracker = CpuTracker::new();
        let mut amd_probe: Option<AmdAdlProbe> = None;
        let mut nvml_probe: Option<NvmlProbe> = None;
        let mut pdh_probe: Option<PdhProbe> = None;
        let mut gpu_probes_inited = false;
        let mut lhm_worker: Option<LhmBridgeWorker> = None;
        let mut lhm_last_attempt: Option<Instant> = None;
        let mut etw_guard: Option<EtwSessionGuard> = None;
        let mut working = snapshot
            .lock()
            .map(|s| (**s).clone())
            .unwrap_or_default();

        loop {
            let (active, shutdown, tracked_pids) = {
                let Ok(ctrl) = control.lock() else {
                    break;
                };
                (
                    ctrl.monitoring_active,
                    ctrl.shutdown,
                    ctrl.tracked_pids.clone(),
                )
            };
            if shutdown {
                break;
            }
            if !active {
                // Keep ETW/LHM stopped when nobody is viewing the Monitor tab or any overlay!
                if etw_guard.is_some() {
                    etw_guard = None;
                }
                if lhm_worker.is_some() {
                    lhm_worker = None;
                    lhm_last_attempt = None;
                }
                std::thread::sleep(Duration::from_millis(1200));
                continue;
            }

            if !gpu_probes_inited {
                gpu_probes_inited = true;
                nvml_probe = NvmlProbe::try_init();
                if nvml_probe.is_none() {
                    amd_probe = AmdAdlProbe::try_init();
                }
                pdh_probe = PdhProbe::try_init();
            }

            if etw_guard.is_none() {
                etw_guard = Some(EtwSessionGuard::try_start());
            }
            let bridge_needs_start = match &lhm_worker {
                Some(w) => !w.is_alive(),
                None => true,
            };
            if bridge_needs_start {
                let can_retry = lhm_last_attempt
                    .map(|t| t.elapsed() >= Duration::from_secs(5))
                    .unwrap_or(true);
                if can_retry {
                    lhm_last_attempt = Some(Instant::now());
                    lhm_worker = LhmBridgeWorker::try_start();
                }
            }

            if let Ok(mut store) = etw_store().lock() {
                store.tracked_pids = tracked_pids.clone();
            }

            let lhm_pkt = lhm_worker.as_ref().and_then(|w| w.read());
            let mut cpu_pct = cpu_tracker.sample_total_cpu();
            if cpu_pct <= 0.01 {
                if let Some(v) = lhm_pkt.as_ref().and_then(|p| p.cpu_load) {
                    cpu_pct = v;
                }
            }
            let (ram_used_gb, ram_total_gb, ram_pct) = sample_system_ram();

            let (pdh_gpu_pct, pdh_per_pid_gpu, pdh_acpi_temp, pdh_disk_pct, pdh_dpc_pct) =
                match pdh_probe.as_mut() {
                    Some(p) => p.sample(),
                    None => (None, HashMap::new(), None, None, None),
                };

            let (
                mut gpu_pct,
                mut gpu_temp_c,
                mut gpu_hotspot_c,
                mut gpu_power_w,
                mut gpu_clock_mhz,
                mut gpu_mem_clock_mhz,
                mut gpu_fan_pct,
                mut gpu_backend,
            ) = if let Some(nv) = nvml_probe.as_ref() {
                let (l, t, pw) = nv.sample();
                (l, t, None, pw, None, None, None, "NVIDIA NVML".to_string())
            } else if let Some(amd) = amd_probe.as_ref() {
                let (l, t, hs, pw, clk, mclk, fan) = amd.sample();
                (l, t, hs, pw, clk, mclk, fan, "AMD ADL".to_string())
            } else {
                (
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    "Windows PDH".to_string(),
                )
            };

            let mut gpu_voltage_v = None;
            let mut gpu_fan_rpm = None;
            let mut vram_used_gb = None;
            let mut vram_total_gb = None;
            let mut vram_pct = None;
            let mut vram_temp_c = None;
            let mut cpu_max_core = None;
            let mut cpu_clock_avg_mhz = None;
            let mut cpu_clock_max_mhz = None;
            let mut cpu_power_w = None;
            let mut cpu_voltage_v = None;
            let mut disk_load_pct = pdh_disk_pct;
            let mut disk_temp_c = None;
            let mut mobo_temp_c = None;
            let mut net_down_mbps = None;
            let mut net_up_mbps = None;
            let mut lhm_cpu_temp = None;
            let mut live_sensors: Vec<LiveHardwareSensor> = Vec::new();
            let bridge_active = lhm_pkt.is_some();

            if let Some(pkt) = lhm_pkt {
                lhm_cpu_temp = pkt.cpu_temp;
                cpu_max_core = pkt.cpu_max_core;
                cpu_clock_avg_mhz = pkt.cpu_clock_avg;
                cpu_clock_max_mhz = pkt.cpu_clock_max;
                cpu_power_w = pkt.cpu_power;
                cpu_voltage_v = pkt.cpu_voltage;
                gpu_pct = gpu_pct.or(pkt.gpu_load);
                gpu_temp_c = gpu_temp_c.or(pkt.gpu_temp);
                gpu_hotspot_c = gpu_hotspot_c.or(pkt.gpu_hotspot);
                gpu_clock_mhz = pkt.gpu_clock.or(gpu_clock_mhz);
                gpu_mem_clock_mhz = pkt.gpu_mem_clock.or(gpu_mem_clock_mhz);
                gpu_power_w = gpu_power_w.or(pkt.gpu_power);
                gpu_voltage_v = pkt.gpu_voltage;
                gpu_fan_pct = pkt.gpu_fan_pct.or(gpu_fan_pct);
                gpu_fan_rpm = pkt.gpu_fan_rpm;
                vram_used_gb = pkt.vram_used_gb;
                vram_total_gb = pkt.vram_total_gb;
                vram_pct = pkt.vram_pct;
                vram_temp_c = pkt.vram_temp;
                disk_load_pct = pkt.disk_load.or(disk_load_pct);
                disk_temp_c = pkt.disk_temp;
                mobo_temp_c = pkt.mobo_temp;
                net_down_mbps = pkt.net_down_mbps;
                net_up_mbps = pkt.net_up_mbps;
                live_sensors = pkt.all;
                if gpu_backend != "Windows PDH" {
                    gpu_backend = format!("LHM + {}", gpu_backend);
                } else {
                    gpu_backend = "LibreHardwareMonitor".to_string();
                }
            }

            if gpu_pct.is_none() {
                gpu_pct = pdh_gpu_pct;
            }
            if gpu_temp_c.is_none() {
                gpu_hotspot_c = None;
            }
            if gpu_power_w == Some(0.0) {
                gpu_power_w = None;
            }

            let (cpu_temp_c, cpu_temp_source) = if let Some(t) = lhm_cpu_temp {
                (Some(t), "PawnIO / LHM".to_string())
            } else if let Some(t) = read_hwinfo_cpu_temp() {
                (Some(t), "HWiNFO".to_string())
            } else if let Some(t) = pdh_acpi_temp {
                (Some(t), "ACPI".to_string())
            } else if elevated {
                (None, "Aguardando PawnIO / LHM".to_string())
            } else {
                (None, "Requer Admin / HWiNFO".to_string())
            };

            let etw_active = etw_guard.as_ref().map(|g| g.active).unwrap_or(false);
            let etw_status = etw_guard
                .as_ref()
                .map(|g| g.status.clone())
                .unwrap_or_else(|| "Inativo".to_string());

            cpu_tracker.prune(&tracked_pids);
            let mut per_pid = HashMap::new();
            for &pid in &tracked_pids {
                let (p_cpu, p_ram) = cpu_tracker.sample_pid(pid);
                let p_gpu = pdh_per_pid_gpu.get(&pid).copied().unwrap_or(0.0);
                let (fps, ft, low1, ft_samples) = if etw_active {
                    EtwSessionGuard::compute_pid_fps(pid)
                } else {
                    (None, None, None, Vec::new())
                };
                per_pid.insert(
                    pid,
                    PidPerf {
                        fps,
                        frametime_ms: ft,
                        low1_fps: low1,
                        frametime_samples: ft_samples,
                        cpu_pct: p_cpu,
                        gpu_pct: p_gpu,
                        ram_mb: p_ram,
                    },
                );
            }

            {
                let s = &mut working;
                s.cpu_pct = cpu_pct;
                s.cpu_max_core = cpu_max_core;
                s.cpu_temp_c = cpu_temp_c;
                s.cpu_clock_avg_mhz = cpu_clock_avg_mhz;
                s.cpu_clock_max_mhz = cpu_clock_max_mhz;
                s.cpu_power_w = cpu_power_w;
                s.cpu_voltage_v = cpu_voltage_v;
                s.cpu_temp_source = cpu_temp_source;
                s.cpu_name = cpu_name.clone();

                s.gpu_pct = gpu_pct;
                s.gpu_temp_c = gpu_temp_c;
                s.gpu_hotspot_c = gpu_hotspot_c;
                s.gpu_clock_mhz = gpu_clock_mhz;
                s.gpu_mem_clock_mhz = gpu_mem_clock_mhz;
                s.gpu_power_w = gpu_power_w;
                s.gpu_voltage_v = gpu_voltage_v;
                s.gpu_fan_pct = gpu_fan_pct;
                s.gpu_fan_rpm = gpu_fan_rpm;
                s.vram_used_gb = vram_used_gb;
                s.vram_total_gb = vram_total_gb;
                s.vram_pct = vram_pct;
                s.vram_temp_c = vram_temp_c;
                s.gpu_name = gpu_name.clone();
                s.gpu_backend = gpu_backend;

                s.ram_used_gb = ram_used_gb;
                s.ram_total_gb = ram_total_gb;
                s.ram_pct = ram_pct;

                s.disk_load_pct = disk_load_pct;
                s.disk_temp_c = disk_temp_c;
                s.mobo_temp_c = mobo_temp_c;
                s.dpc_latency_pct = pdh_dpc_pct;
                s.net_down_mbps = net_down_mbps;
                s.net_up_mbps = net_up_mbps;

                s.is_elevated = elevated;
                s.etw_active = etw_active;
                s.etw_status = etw_status;
                s.bridge_active = bridge_active;
                if !live_sensors.is_empty() {
                    s.live_sensors = live_sensors;
                }
                let best_fps = per_pid
                    .values()
                    .filter_map(|p| p.fps)
                    .max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                let best_ft = per_pid
                    .values()
                    .filter_map(|p| p.frametime_ms)
                    .next();
                if let Some(f) = best_fps {
                    s.fps_hist.push(f);
                    if s.fps_hist.len() > 48 {
                        s.fps_hist.remove(0);
                    }
                }
                let best_ft_samples = per_pid
                    .values()
                    .find(|p| p.frametime_samples.len() >= 4)
                    .map(|p| p.frametime_samples.clone());
                if let Some(samples) = best_ft_samples {
                    s.frametime_hist = samples;
                } else if let Some(ft) = best_ft {
                    s.frametime_hist.push(ft);
                    if s.frametime_hist.len() > 48 {
                        s.frametime_hist.remove(0);
                    }
                }
                s.gpu_hist.push(gpu_pct.unwrap_or(0.0));
                if s.gpu_hist.len() > 48 {
                    s.gpu_hist.remove(0);
                }
                s.cpu_hist.push(cpu_pct);
                if s.cpu_hist.len() > 48 {
                    s.cpu_hist.remove(0);
                }
                s.ram_hist.push(ram_pct);
                if s.ram_hist.len() > 48 {
                    s.ram_hist.remove(0);
                }
                s.per_pid = per_pid;
                s.updated_at = Some(Instant::now());
            }
            if let Ok(mut guard) = snapshot.lock() {
                *guard = Arc::new(working.clone());
            }

            std::thread::sleep(Duration::from_millis(1000));
        }

        drop(etw_guard);
        drop(lhm_worker);
    }

    // =========================================================================
    // Per-Window Click-Through Floating HUD Overlay (Full Custom Layout, Pure GDI)
    // =========================================================================

    const CHROMA_KEY_BGR: u32 = 0x0001_0001; // RGB(1, 0, 1) — transparent outside custom cards

    #[derive(Clone)]
    struct RenderedOverlayItem {
        item: OverlayItem,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        scale: f32,
        val_num: Option<f32>,
        val_str: String,
        history: Vec<f32>,
        account_label: String,
        clock_str: String,
    }

    #[derive(Clone)]
    struct OverlayRenderData {
        items: Vec<RenderedOverlayItem>,
    }

    static OVERLAY_PAINT_MAP: OnceLock<Mutex<HashMap<isize, OverlayRenderData>>> = OnceLock::new();

    fn overlay_paint_map() -> &'static Mutex<HashMap<isize, OverlayRenderData>> {
        OVERLAY_PAINT_MAP.get_or_init(|| Mutex::new(HashMap::new()))
    }

    #[inline]
    fn rgb_to_colorref(rgb: [u8; 3]) -> COLORREF {
        let mut r = rgb[0];
        let g = rgb[1];
        let b = rgb[2];
        if r == 1 && g == 0 && b == 1 {
            r = 2;
        }
        COLORREF(((b as u32) << 16) | ((g as u32) << 8) | (r as u32))
    }

    unsafe extern "system" fn overlay_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        const WM_PAINT: u32 = 0x000F;
        const WM_ERASEBKGND: u32 = 0x0014;
        if msg == WM_ERASEBKGND {
            return LRESULT(1);
        }
        if msg == WM_PAINT {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            let w = (rc.right - rc.left).max(1);
            let h = (rc.bottom - rc.top).max(1);

            let data = overlay_paint_map()
                .lock()
                .ok()
                .and_then(|m| m.get(&(hwnd.0 as isize)).cloned());

            let mem_dc = CreateCompatibleDC(Some(hdc));
            let bmp = CreateCompatibleBitmap(hdc, w, h);
            let old_bmp = SelectObject(mem_dc, bmp.into());

            // Fill with chroma-key so transparent regions outside user boxes are click-through & invisible
            let key_brush = CreateSolidBrush(COLORREF(CHROMA_KEY_BGR));
            let _ = FillRect(mem_dc, &rc, key_brush);
            let _ = DeleteObject(key_brush.into());

            let _ = SetBkMode(mem_dc, TRANSPARENT);
            let font_face = to_wide("Segoe UI");

            if let Some(d) = data {
                for ri in &d.items {
                    let it = &ri.item;
                    let fs = ((it.font_size * ri.scale).round() as i32).clamp(9, 64);

                    // Compute effective value color (applying alert thresholds)
                    let mut val_rgb = it.color_rgb;
                    if let Some(v) = ri.val_num {
                        if let Some(hi) = it.warn_above {
                            if v >= hi {
                                val_rgb = [244, 63, 94]; // rose alert
                            }
                        }
                        if let Some(lo) = it.warn_below {
                            if v <= lo {
                                val_rgb = [244, 63, 94];
                            }
                        }
                    }

                    match it.kind {
                        OverlayItemKind::Box => {
                            let bg_rgb = if it.bg_rgba[3] > 8 {
                                [it.bg_rgba[0], it.bg_rgba[1], it.bg_rgba[2]]
                            } else {
                                [11, 16, 27]
                            };
                            let fill_br = CreateSolidBrush(rgb_to_colorref(bg_rgb));
                            let border_col = it.border_rgb.unwrap_or(bg_rgb);
                            let pen = CreatePen(PS_SOLID, 1, rgb_to_colorref(border_col));
                            let old_p = SelectObject(mem_dc, pen.into());
                            let old_b = SelectObject(mem_dc, fill_br.into());
                            let rad = ((it.corner_radius * 2.0 * ri.scale).round() as i32).clamp(0, 32);
                            let _ = RoundRect(mem_dc, ri.x, ri.y, ri.x + ri.w, ri.y + ri.h, rad, rad);
                            SelectObject(mem_dc, old_p);
                            SelectObject(mem_dc, old_b);
                            let _ = DeleteObject(pen.into());
                            let _ = DeleteObject(fill_br.into());
                        }
                        OverlayItemKind::Graph => {
                            let bg_rgb = if it.bg_rgba[3] > 8 {
                                [it.bg_rgba[0], it.bg_rgba[1], it.bg_rgba[2]]
                            } else {
                                [22, 32, 51]
                            };
                            let fill_br = CreateSolidBrush(rgb_to_colorref(bg_rgb));
                            let bcol = it.border_rgb.unwrap_or([39, 53, 79]);
                            let pen = CreatePen(PS_SOLID, 1, rgb_to_colorref(bcol));
                            let old_p = SelectObject(mem_dc, pen.into());
                            let old_b = SelectObject(mem_dc, fill_br.into());
                            let rad = ((it.corner_radius * 2.0 * ri.scale).round() as i32).clamp(0, 20);
                            let _ = RoundRect(mem_dc, ri.x, ri.y, ri.x + ri.w, ri.y + ri.h, rad, rad);
                            SelectObject(mem_dc, old_p);
                            SelectObject(mem_dc, old_b);
                            let _ = DeleteObject(pen.into());
                            let _ = DeleteObject(fill_br.into());

                            // Subtle horizontal reference lines inside graph (33% and 66% height)
                            let g_pad_top = (fs + 6).min(ri.h / 2);
                            let gx0 = ri.x + 4;
                            let gy0 = ri.y + g_pad_top;
                            let gw = (ri.w - 8).max(8) as f32;
                            let gh = (ri.h - g_pad_top - 4).max(8) as f32;

                            let ref_pen = CreatePen(PS_SOLID, 1, rgb_to_colorref([35, 48, 72]));
                            let op_ref = SelectObject(mem_dc, ref_pen.into());
                            for frac_line in [0.33f32, 0.66f32] {
                                let ly = gy0 + (frac_line * gh) as i32;
                                let _ = MoveToEx(mem_dc, gx0, ly, None);
                                let _ = LineTo(mem_dc, gx0 + gw as i32, ly);
                            }
                            SelectObject(mem_dc, op_ref);
                            let _ = DeleteObject(ref_pen.into());

                            // Draw shaded area + smooth rolling polyline with smart auto-scaling
                            if ri.history.len() >= 2 {
                                let mut sorted = ri.history.clone();
                                sorted.sort_by(|a, b| {
                                    a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)
                                });
                                let med = sorted[sorted.len() / 2];
                                let p95 = sorted[((sorted.len() as f32 * 0.95) as usize)
                                    .min(sorted.len() - 1)];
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
                                let n = ri.history.len();
                                let bottom_y = gy0 + gh as i32;
                                let mut pts: Vec<POINT> = Vec::with_capacity(n + 2);
                                for (idx, &v) in ri.history.iter().enumerate() {
                                    let fx = idx as f32 / (n - 1) as f32;
                                    let fy = ((v - min_v) / span).clamp(0.05, 0.96);
                                    let px = gx0 + (fx * gw) as i32;
                                    let py = gy0 + ((1.0 - fy) * gh) as i32;
                                    pts.push(POINT { x: px, y: py });
                                }
                                // Soft dark-tinted fill polygon beneath curve
                                let mut poly = pts.clone();
                                if let (Some(last), Some(first)) = (pts.last().copied(), pts.first().copied()) {
                                    poly.push(POINT { x: last.x, y: bottom_y });
                                    poly.push(POINT { x: first.x, y: bottom_y });
                                    let fill_rgb = [
                                        ((bg_rgb[0] as f32 * 0.72) + (val_rgb[0] as f32 * 0.28)) as u8,
                                        ((bg_rgb[1] as f32 * 0.72) + (val_rgb[1] as f32 * 0.28)) as u8,
                                        ((bg_rgb[2] as f32 * 0.72) + (val_rgb[2] as f32 * 0.28)) as u8,
                                    ];
                                    let area_br = CreateSolidBrush(rgb_to_colorref(fill_rgb));
                                    let area_pen = CreatePen(PS_SOLID, 1, rgb_to_colorref(fill_rgb));
                                    let op_a = SelectObject(mem_dc, area_pen.into());
                                    let ob_a = SelectObject(mem_dc, area_br.into());
                                    let _ = Polygon(mem_dc, &poly);
                                    SelectObject(mem_dc, op_a);
                                    SelectObject(mem_dc, ob_a);
                                    let _ = DeleteObject(area_pen.into());
                                    let _ = DeleteObject(area_br.into());
                                }
                                // Crisp 2px waveform line on top
                                let gpen = CreatePen(PS_SOLID, 2, rgb_to_colorref(val_rgb));
                                let op = SelectObject(mem_dc, gpen.into());
                                for (idx, pt) in pts.iter().enumerate() {
                                    if idx == 0 {
                                        let _ = MoveToEx(mem_dc, pt.x, pt.y, None);
                                    } else {
                                        let _ = LineTo(mem_dc, pt.x, pt.y);
                                    }
                                }
                                SelectObject(mem_dc, op);
                                let _ = DeleteObject(gpen.into());
                            }

                            // Top-left label + value text
                            let fnt = CreateFontW(
                                -fs,
                                0,
                                0,
                                0,
                                FW_BOLD.0 as i32,
                                0,
                                0,
                                0,
                                FONT_CHARSET(0),
                                FONT_OUTPUT_PRECISION(0),
                                FONT_CLIP_PRECISION(0),
                                FONT_QUALITY(5),
                                0,
                                PCWSTR(font_face.as_ptr()),
                            );
                            let of = SelectObject(mem_dc, fnt.into());
                            let mut txt = String::new();
                            if it.show_label && !it.label.is_empty() {
                                txt.push_str(&it.label);
                                txt.push(' ');
                            }
                            txt.push_str(&ri.val_str);
                            if it.show_unit && !it.unit.is_empty() {
                                txt.push(' ');
                                txt.push_str(&it.unit);
                            }
                            let _ = SetTextColor(mem_dc, rgb_to_colorref(val_rgb));
                            let mut tw = to_wide(&txt);
                            tw.pop();
                            let mut trc = RECT {
                                left: ri.x + 6,
                                top: ri.y + 3,
                                right: ri.x + ri.w - 4,
                                bottom: ri.y + fs + 6,
                            };
                            let _ = DrawTextW(
                                mem_dc,
                                &mut tw,
                                &mut trc,
                                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOCLIP,
                            );
                            SelectObject(mem_dc, of);
                            let _ = DeleteObject(fnt.into());
                        }
                        OverlayItemKind::Bar => {
                            let fnt = CreateFontW(
                                -fs,
                                0,
                                0,
                                0,
                                if it.bold { FW_BOLD.0 } else { FW_SEMIBOLD.0 } as i32,
                                0,
                                0,
                                0,
                                FONT_CHARSET(0),
                                FONT_OUTPUT_PRECISION(0),
                                FONT_CLIP_PRECISION(0),
                                FONT_QUALITY(5),
                                0,
                                PCWSTR(font_face.as_ptr()),
                            );
                            let of = SelectObject(mem_dc, fnt.into());
                            if it.show_label && !it.label.is_empty() {
                                let _ = SetTextColor(mem_dc, rgb_to_colorref(it.label_rgb));
                                let mut lw = to_wide(&it.label);
                                lw.pop();
                                let mut lrc = RECT {
                                    left: ri.x,
                                    top: ri.y,
                                    right: ri.x + ri.w,
                                    bottom: ri.y + fs + 4,
                                };
                                let _ = DrawTextW(
                                    mem_dc,
                                    &mut lw,
                                    &mut lrc,
                                    DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOCLIP,
                                );
                            }
                            let vtxt = if it.show_unit && !it.unit.is_empty() {
                                format!("{}{}", ri.val_str, it.unit)
                            } else {
                                ri.val_str.clone()
                            };
                            let _ = SetTextColor(mem_dc, rgb_to_colorref(val_rgb));
                            let mut vw = to_wide(&vtxt);
                            vw.pop();
                            let mut vrc = RECT {
                                left: ri.x,
                                top: ri.y,
                                right: ri.x + ri.w,
                                bottom: ri.y + fs + 4,
                            };
                            let _ = DrawTextW(
                                mem_dc,
                                &mut vw,
                                &mut vrc,
                                DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOCLIP,
                            );
                            SelectObject(mem_dc, of);
                            let _ = DeleteObject(fnt.into());

                            let bar_y = ri.y + fs + 6;
                            let bar_h = ((it.height * ri.scale).round() as i32).clamp(4, 24);
                            let track_br = CreateSolidBrush(rgb_to_colorref([30, 41, 59]));
                            let track_pen = CreatePen(PS_SOLID, 1, rgb_to_colorref([51, 65, 85]));
                            let op = SelectObject(mem_dc, track_pen.into());
                            let ob = SelectObject(mem_dc, track_br.into());
                            let _ = RoundRect(mem_dc, ri.x, bar_y, ri.x + ri.w, bar_y + bar_h, bar_h, bar_h);
                            SelectObject(mem_dc, op);
                            SelectObject(mem_dc, ob);
                            let _ = DeleteObject(track_pen.into());
                            let _ = DeleteObject(track_br.into());

                            let frac = ri
                                .val_num
                                .map(|v| {
                                    ((v - it.min_val) / (it.max_val - it.min_val).max(0.1))
                                        .clamp(0.0, 1.0)
                                })
                                .unwrap_or(0.0);
                            let fw = ((ri.w as f32) * frac).round() as i32;
                            if fw > 2 {
                                let fbr = CreateSolidBrush(rgb_to_colorref(val_rgb));
                                let fpen = CreatePen(PS_SOLID, 1, rgb_to_colorref(val_rgb));
                                let op2 = SelectObject(mem_dc, fpen.into());
                                let ob2 = SelectObject(mem_dc, fbr.into());
                                let _ = RoundRect(
                                    mem_dc,
                                    ri.x,
                                    bar_y,
                                    ri.x + fw.max(bar_h).min(ri.w),
                                    bar_y + bar_h,
                                    bar_h,
                                    bar_h,
                                );
                                SelectObject(mem_dc, op2);
                                SelectObject(mem_dc, ob2);
                                let _ = DeleteObject(fpen.into());
                                let _ = DeleteObject(fbr.into());
                            }
                        }
                        OverlayItemKind::Value
                        | OverlayItemKind::Text
                        | OverlayItemKind::Clock
                        | OverlayItemKind::AccountName => {
                            let weight = if it.bold { FW_BOLD.0 } else { FW_NORMAL.0 } as i32;
                            let fnt = CreateFontW(
                                -fs,
                                0,
                                0,
                                0,
                                weight,
                                0,
                                0,
                                0,
                                FONT_CHARSET(0),
                                FONT_OUTPUT_PRECISION(0),
                                FONT_CLIP_PRECISION(0),
                                FONT_QUALITY(5),
                                0,
                                PCWSTR(font_face.as_ptr()),
                            );
                            let of = SelectObject(mem_dc, fnt.into());

                            let full_txt = match it.kind {
                                OverlayItemKind::Text => it.label.clone(),
                                OverlayItemKind::Clock => ri.clock_str.clone(),
                                OverlayItemKind::AccountName => ri.account_label.clone(),
                                _ => {
                                    let mut s = String::new();
                                    if it.show_label && !it.label.is_empty() {
                                        s.push_str(&it.label);
                                        s.push(' ');
                                    }
                                    s.push_str(&ri.val_str);
                                    if it.show_unit && !it.unit.is_empty() {
                                        if it.unit != "%" && it.unit != "°C" {
                                            s.push(' ');
                                        }
                                        s.push_str(&it.unit);
                                    }
                                    s
                                }
                            };

                            // Crisp 1px dark drop shadow so floating text stays readable over bright game scenes
                            let _ = SetTextColor(mem_dc, rgb_to_colorref([6, 9, 15]));
                            let mut sw = to_wide(&full_txt);
                            sw.pop();
                            let mut src = RECT {
                                left: ri.x + 1,
                                top: ri.y + 1,
                                right: ri.x + ri.w + 80,
                                bottom: ri.y + fs + 8,
                            };
                            let _ = DrawTextW(
                                mem_dc,
                                &mut sw,
                                &mut src,
                                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOCLIP,
                            );

                            let _ = SetTextColor(mem_dc, rgb_to_colorref(val_rgb));
                            let mut tw = to_wide(&full_txt);
                            tw.pop();
                            let mut trc = RECT {
                                left: ri.x,
                                top: ri.y,
                                right: ri.x + ri.w + 80,
                                bottom: ri.y + fs + 8,
                            };
                            let _ = DrawTextW(
                                mem_dc,
                                &mut tw,
                                &mut trc,
                                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOCLIP,
                            );

                            SelectObject(mem_dc, of);
                            let _ = DeleteObject(fnt.into());
                        }
                    }
                }
            }

            let _ = BitBlt(hdc, 0, 0, w, h, Some(mem_dc), 0, 0, SRCCOPY);
            SelectObject(mem_dc, old_bmp);
            let _ = DeleteObject(bmp.into());
            let _ = DeleteDC(mem_dc);

            let _ = EndPaint(hwnd, &ps);
            return LRESULT(0);
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    pub fn overlay_thread_main(
        snapshot: Arc<Mutex<Arc<PerfSnapshot>>>,
        control: Arc<Mutex<MonitorControl>>,
    ) {
        let class_w = to_wide("RbxMultiPerfHudOverlay");
        let hinst: HINSTANCE = unsafe { GetModuleHandleW(PCWSTR::null()).unwrap_or_default().into() };
        let wc = WNDCLASSW {
            lpfnWndProc: Some(overlay_wnd_proc),
            hInstance: hinst,
            lpszClassName: PCWSTR(class_w.as_ptr()),
            ..Default::default()
        };
        unsafe {
            let _ = RegisterClassW(&wc);
        }

        // Map: target Roblox PID -> overlay HWND
        let mut active_overlays: HashMap<u32, HWND> = HashMap::new();

        loop {
            let (shutdown, targets, settings) = {
                let Ok(ctrl) = control.lock() else {
                    break;
                };
                (
                    ctrl.shutdown,
                    ctrl.overlay_targets.clone(),
                    ctrl.settings.clone(),
                )
            };

            if shutdown {
                break;
            }

            // Pump any pending Win32 messages for our overlay windows
            unsafe {
                let mut msg = MSG::default();
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }

            if !settings.enabled || targets.is_empty() {
                if !active_overlays.is_empty() {
                    for (_, ov_hwnd) in active_overlays.drain() {
                        if let Ok(mut map) = overlay_paint_map().lock() {
                            map.remove(&(ov_hwnd.0 as isize));
                        }
                        unsafe {
                            let _ = DestroyWindow(ov_hwnd);
                        }
                    }
                }
                std::thread::sleep(Duration::from_millis(900));
                continue;
            }

            // Destroy overlays for PIDs no longer in targets
            let wanted_pids: Vec<u32> = targets.iter().map(|t| t.pid).collect();
            let to_remove: Vec<u32> = active_overlays
                .keys()
                .copied()
                .filter(|p| !wanted_pids.contains(p))
                .collect();
            for pid in to_remove {
                if let Some(ov_hwnd) = active_overlays.remove(&pid) {
                    if let Ok(mut map) = overlay_paint_map().lock() {
                        map.remove(&(ov_hwnd.0 as isize));
                    }
                    unsafe {
                        let _ = DestroyWindow(ov_hwnd);
                    }
                }
            }

            let snap = snapshot
                .lock()
                .map(|s| Arc::clone(&*s))
                .unwrap_or_else(|_| Arc::new(PerfSnapshot::default()));
            let clock_now = local_time_hms();
            let layout = &settings.layout;

            for target in &targets {
                let target_hwnd = HWND(target.hwnd as *mut c_void);
                let visible = unsafe {
                    IsWindow(Some(target_hwnd)).as_bool()
                        && IsWindowVisible(target_hwnd).as_bool()
                        && !IsIconic(target_hwnd).as_bool()
                };

                if !visible {
                    if let Some(&ov_hwnd) = active_overlays.get(&target.pid) {
                        unsafe {
                            let _ = ShowWindow(ov_hwnd, SW_HIDE);
                        }
                    }
                    continue;
                }

                let mut client_rc = RECT::default();
                let mut origin = POINT { x: 0, y: 0 };
                unsafe {
                    let _ = GetClientRect(target_hwnd, &mut client_rc);
                    let _ = ClientToScreen(target_hwnd, &mut origin);
                }
                let cw = client_rc.right - client_rc.left;
                let ch = client_rc.bottom - client_rc.top;
                if cw < 120 || ch < 80 {
                    continue;
                }

                // Filter visible items (also respecting the quick sensor toggles from Painel & Contas)
                let visible_items: Vec<&OverlayItem> = layout
                    .items
                    .iter()
                    .filter(|it| {
                        if !it.visible {
                            return false;
                        }
                        match it.kind {
                            OverlayItemKind::Value
                            | OverlayItemKind::Bar
                            | OverlayItemKind::Graph => is_sensor_quick_enabled(it.sensor, &settings),
                            _ => true,
                        }
                    })
                    .collect();

                if visible_items.is_empty() {
                    if let Some(&ov_hwnd) = active_overlays.get(&target.pid) {
                        unsafe {
                            let _ = ShowWindow(ov_hwnd, SW_HIDE);
                        }
                    }
                    continue;
                }

                let scale = layout.scale.clamp(0.4, 2.2);
                // Compute un-offset raw bounds of visible items so scaling happens uniformly around group origin
                let mut raw_min_x = f32::MAX;
                let mut raw_min_y = f32::MAX;
                let mut raw_max_x = f32::MIN;
                let mut raw_max_y = f32::MIN;
                for it in &visible_items {
                    let (bw, bh) = it.estimated_bounds();
                    raw_min_x = raw_min_x.min(it.x);
                    raw_min_y = raw_min_y.min(it.y);
                    raw_max_x = raw_max_x.max(it.x + bw);
                    raw_max_y = raw_max_y.max(it.y + bh);
                }
                let raw_w = (raw_max_x - raw_min_x).max(20.0);
                let raw_h = (raw_max_y - raw_min_y).max(16.0);
                let scaled_w = raw_w * scale;
                let scaled_h = raw_h * scale;

                // Adaptive fit factor so even a tiny 480x320 Eco AFK Roblox window displays the HUD cleanly
                let win_factor = ((cw as f32 / OverlayLayout::DESIGN_W)
                    .min(ch as f32 / OverlayLayout::DESIGN_H))
                .clamp(0.50, 1.35);
                let eff_scale = (scale * win_factor).clamp(0.40, 2.2);

                let pad = 4i32;
                let ov_w = ((raw_w * eff_scale).ceil() as i32 + pad * 2)
                    .clamp(48, (cw - 8).max(48));
                let ov_h = ((raw_h * eff_scale).ceil() as i32 + pad * 2)
                    .clamp(28, (ch - 8).max(28));

                // Map clamped design-space position onto the Roblox client window!
                let design_x = (raw_min_x + layout.offset_x)
                    .clamp(0.0, (OverlayLayout::DESIGN_W - scaled_w).max(0.0));
                let design_y = (raw_min_y + layout.offset_y)
                    .clamp(0.0, (OverlayLayout::DESIGN_H - scaled_h).max(0.0));
                let norm_x = (design_x / (OverlayLayout::DESIGN_W - scaled_w).max(1.0)).clamp(0.0, 1.0);
                let norm_y = (design_y / (OverlayLayout::DESIGN_H - scaled_h).max(1.0)).clamp(0.0, 1.0);
                let ox = origin.x + ((cw - ov_w).max(0) as f32 * norm_x).round() as i32;
                let oy = origin.y + ((ch - ov_h).max(0) as f32 * norm_y).round() as i32;

                // Hide the floating overlay if another window (e.g. RbxMulti Manager!) covers Roblox here!
                let occluded =
                    unsafe { is_overlay_rect_occluded(target_hwnd, ox, oy, ov_w, ov_h, &active_overlays) };
                if occluded {
                    if let Some(&ov_hwnd) = active_overlays.get(&target.pid) {
                        unsafe {
                            let _ = ShowWindow(ov_hwnd, SW_HIDE);
                        }
                    }
                    continue;
                }

                let rendered: Vec<RenderedOverlayItem> = visible_items
                    .iter()
                    .map(|it| {
                        let (bw, bh) = it.estimated_bounds();
                        let rx = ((it.x - raw_min_x) * eff_scale).round() as i32 + pad;
                        let ry = ((it.y - raw_min_y) * eff_scale).round() as i32 + pad;
                        let rw = (bw * eff_scale).round() as i32;
                        let rh = (bh * eff_scale).round() as i32;
                        let (val_num, val_str) =
                            read_item_sensor_value(it, &snap, target.pid, target.target_fps_hint);
                        let history = if it.kind == OverlayItemKind::Graph {
                            if it.sensor == OverlaySensor::Frametime {
                                if let Some(ps) = snap
                                    .per_pid
                                    .get(&target.pid)
                                    .filter(|p| p.frametime_samples.len() >= 2)
                                {
                                    ps.frametime_samples.clone()
                                } else {
                                    sensor_history(it.sensor, &snap).to_vec()
                                }
                            } else {
                                sensor_history(it.sensor, &snap).to_vec()
                            }
                        } else {
                            Vec::new()
                        };
                        RenderedOverlayItem {
                            item: (*it).clone(),
                            x: rx,
                            y: ry,
                            w: rw,
                            h: rh,
                            scale: eff_scale,
                            val_num,
                            val_str,
                            history,
                            account_label: target.label.clone(),
                            clock_str: clock_now.clone(),
                        }
                    })
                    .collect();

                let ov_hwnd = match active_overlays.get(&target.pid).copied() {
                    Some(h) => h,
                    None => {
                        let ex = WS_EX_TOPMOST
                            | WS_EX_TOOLWINDOW
                            | WS_EX_NOACTIVATE
                            | WS_EX_TRANSPARENT
                            | WS_EX_LAYERED;
                        let created = unsafe {
                            CreateWindowExW(
                                ex,
                                PCWSTR(class_w.as_ptr()),
                                PCWSTR::null(),
                                WS_POPUP,
                                ox,
                                oy,
                                ov_w,
                                ov_h,
                                None,
                                None,
                                Some(hinst),
                                None,
                            )
                        };
                        let Ok(h) = created else {
                            continue;
                        };
                        active_overlays.insert(target.pid, h);
                        h
                    }
                };

                if let Ok(mut map) = overlay_paint_map().lock() {
                    map.insert(ov_hwnd.0 as isize, OverlayRenderData { items: rendered });
                }

                unsafe {
                    let _ = SetLayeredWindowAttributes(
                        ov_hwnd,
                        COLORREF(CHROMA_KEY_BGR),
                        settings.opacity.clamp(90, 255),
                        LWA_COLORKEY | LWA_ALPHA,
                    );
                    let _ = ShowWindow(ov_hwnd, SW_SHOWNOACTIVATE);
                    let _ = SetWindowPos(
                        ov_hwnd,
                        Some(HWND_TOPMOST),
                        ox,
                        oy,
                        ov_w,
                        ov_h,
                        SWP_NOACTIVATE | SWP_SHOWWINDOW,
                    );
                    let _ = InvalidateRect(Some(ov_hwnd), None, false);
                }
            }

            // Pump immediately so WM_PAINT runs right away
            unsafe {
                let mut msg = MSG::default();
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }

            std::thread::sleep(Duration::from_millis(350));
        }

        for (_, ov_hwnd) in active_overlays.drain() {
            if let Ok(mut map) = overlay_paint_map().lock() {
                map.remove(&(ov_hwnd.0 as isize));
            }
            unsafe {
                let _ = DestroyWindow(ov_hwnd);
            }
        }
    }
}
