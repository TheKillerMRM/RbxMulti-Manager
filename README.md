<p align="center">
  <strong>Language:</strong> 🇺🇸 <strong>English</strong> | <a href="README.pt.md">🇵🇹 Português</a>
</p>

# RbxMulti Manager

**RbxMulti Manager** is a lightweight, native Windows desktop application built in **Rust** for managing multiple Roblox accounts, running concurrent Roblox instances, limiting/unlocking FPS, customizing offline Roblox settings and FastFlags, automating Anti-AFK pulses, and monitoring real-time system & per-instance performance with external non-injecting overlays.

---

## Download

Get the latest release from [GitHub Releases](https://github.com/TheKillerMRM/RbxMulti-Manager/releases/latest):

- **Installer:** `RbxMultiManager-Setup.exe` (stores data in `%APPDATA%\RbxMultiManager`)
- **Portable:** `RbxMultiManager-Portatil.zip` (extract and run `RbxMultiManager.exe`; includes `portable.flag` to store data in `data\` and `RbxMultiSensors\` for hardware telemetry)

---

## Interface & Features (Tab by Tab)

- [1. Accounts & Login](#1-accounts--login)
- [2. Multi-Instance](#2-multi-instance)
- [3. FPS Limiter](#3-fps-limiter)
- [4. Roblox Config](#4-roblox-config)
- [5. Anti-AFK](#5-anti-afk)
- [6. Performance Monitor](#6-performance-monitor)
- [7. App Settings](#7-app-settings)

---

### 1. Accounts & Login

Manage all your Roblox accounts in one place with DPAPI-encrypted session storage (`CryptProtectData` / `CryptUnprotectData` — cookies never leave your machine in plain text):

- **Official Web Login (WebView2):** Isolated temporary browser session (`https://www.roblox.com/login`) that automatically captures `.ROBLOSECURITY`, user ID, username, and circular avatar headshot—or import cookies manually.
- **Multi-Account Batch Launch:** Select multiple accounts and launch them directly to the Roblox Home page or into a specific Place ID / URL / Private Server / Job ID with staggered delays.
- **Per-Account Customization:** Toggle **Eco AFK** in one click, assign reusable configuration **Profiles**, customize per-account FPS, resolution (`360x240` to `1920x1080`), graphics quality, renderer API, EcoQoS CPU/GPU limits, volume, and Anti-AFK state, or reorder accounts with up/down arrows.
- **Search, Filter & Safe Backup:** Filter by group (`Principal`, `Farm`, `Alt`, `Teste`), validate sessions, and export an account backup (`accounts_backup.json`) with all secret tokens stripped.

![Accounts & Login Tab](docs/screenshots/01-accounts.png)

---

### 2. Multi-Instance

Run multiple Roblox clients simultaneously on Windows without conflict:

- **Singleton Mutex Engine:** Acquires `ROBLOX_singletonEvent` and `ROBLOX_singletonMutex` (and safely closes existing singleton handles if an instance is already running) so new clients do not terminate older ones.
- **Staggered Launch Interval:** Configurable delay (`1.0 s` – `15.0 s`) between launches to prevent CPU/network spikes and ensure per-account settings apply cleanly.
- **Client Detection & Window Control:** Automatically detects Roblox installations (`Roblox`, `Bloxstrap`, `Fishstrap`) and active instances, displaying PID and executable path.
- **Grid Tiling & Process Control:** Arrange all open windows into a clean screen grid (**Organizar em Grade**), highlight/focus any window, toggle per-instance low CPU priority, or close individual/all instances.

![Multi-Instance Tab](docs/screenshots/02-multi-instance.jpg)

---

### 3. FPS Limiter

Control frame rates globally or per account to maximize smoothness or minimize resource usage while farming:

- **FPS Cap & Unlocker:** Writes `DFIntTaskSchedulerTargetFps` (`5` – `999` FPS) and optionally sets `FFlagTaskSchedulerLimitTargetFpsTo2402 = false` to unlock frame rates above 240 FPS.
- **Quick Presets:** One-click presets (`10 Eco AFK`, `24 Leve`, `30 Multi`, `60 Padrão`, `120 Fluido`, `144 Hz`, `240 Hz`, `Ilimitado`) plus custom numeric input.
- **Background CPU Reduction:** Automatically lowers priority (`BELOW_NORMAL`) on unfocused Roblox windows without affecting your active window.
- **Hardware-Aware Load Estimator:** Detects your CPU, RAM, and GPU tier to chart live ETW FPS, simulate 1 vs. N concurrent accounts, and estimate recommended capacity at 60 FPS and 24 FPS Eco.

![FPS Limiter Tab](docs/screenshots/03-fps-limiter.jpg)

---

### 4. Roblox Config

Edit Roblox settings offline without opening a game, and manage reusable configuration profiles:

- **Offline Game Settings (`GlobalBasicSettings_13.xml`):** Configure Auto/Manual Graphics Quality (`1`–`10`), 10-bar Master Volume and Mouse Sensitivity, Camera Mode, Fullscreen, Shift Lock, Performance Stats, and Dark Mode (`appStorage.json` + Roblox account theme sync). Live changes made in-game are also detected automatically.
- **FastFlags (`ClientAppSettings.json`):** Select Graphics API (`Auto`, `D3D11`, `Vulkan`, `OpenGL`), apply global window resolution presets (`360x240` – `1920x1080`), disable shadows (`FIntRenderShadowIntensity = 0`), lower textures, disable Post-FX (`FFlagDisablePostFx`), and reduce background telemetry—with a live JSON preview.
- **Reusable Profiles:** Switch between **Config. Gerais**, **+ Criar / Editar**, and **Meus Perfis** to build custom presets and batch-apply them to selected accounts.

![Roblox Config Tab](docs/screenshots/04-roblox-config.jpg)

---

### 5. Anti-AFK

Prevent Roblox's 20-minute idle disconnect across all running windows:

- **Three Input Modes:**
  - **Hybrid (Recommended):** Combines silent window messages with subtle focus pulses when needed.
  - **Silent Window:** Sends `PostMessageW` inputs without stealing window focus.
  - **Focus Pulse:** Temporarily focuses the window and sends hardware scancode inputs (`SendInput`).
- **Humanized & Randomized Scheduling:** Configurable fixed or randomized Min–Max intervals (`1`–`18 min`), independent per-window timers, randomized key hold/pause timings, and optional action variation (`Space`, `W/S`, `Arrow Keys`).
- **Smart Activity Guard:** Skips pulsing your currently active foreground window if you have been actively playing within the last 10 seconds, and logs every pulse in the activity feed.

![Anti-AFK Tab](docs/screenshots/05-anti-afk.jpg)

---

### 6. Performance Monitor

Real-time hardware telemetry and external, non-injecting floating HUD overlays:

- **Live Telemetry:** Tracks per-instance Roblox FPS, 1% Low, and frametime via Windows **ETW** (`DXGI`/`D3D9`, requires Administrator), plus GPU/CPU load, temperatures, clocks, power, and RAM via Win32, NVML, AMD ADL, PDH, HWiNFO shared memory, and the included `RbxMultiSensors.exe` bridge (LibreHardwareMonitor).
- **External Click-Through HUD:** Renders per-window floating overlays using layered GDI windows (`WS_EX_TRANSPARENT | WS_EX_LAYERED`)—zero DLL injection into Roblox, automatic occlusion hiding, and per-account `HUD ON/OFF` toggles.
- **Visual Overlay Editor & 31+ Sensors:** Switch to **Editor de Overlay** to drag, resize, align, color-code, and customize values, bars, graphs, clocks, and account labels across 5 built-in presets or custom layouts.

![Performance Monitor Tab](docs/screenshots/06-performance.jpg)

---

### 7. App Settings

Configure application behavior, localization, and updates:

- **Instant Multi-Language UI:** Switch between `Auto` (OS locale detection), `Português`, `English`, `Español`, `中文 (简体)`, and `日本語` on the fly.
- **Windows Integration:** Toggle **Start with Windows**, **Start Minimized to System Tray**, or minimize to the tray immediately, and view the active storage mode (`Portable data\` vs. `Installed %APPDATA%`).
- **GitHub Self-Updater:** Check for new releases, enable automatic updates, or pin/install a specific version directly from GitHub Releases.

![App Settings Tab](docs/screenshots/07-settings.jpg)

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `1` – `7` | Switch between tabs (when no input field or modal is focused) |
| `F5` | Refresh Roblox installations, running instances, and avatars |
| `F8` | Global hotkey — trigger an immediate Anti-AFK pulse |
| `Esc` | Close active modal or unfocus text input |

---

## Building from Source

Requires **Windows** and the **Rust** toolchain (`edition = "2021"`):

```powershell
cargo build --release
```

The compiled executable will be generated at `target\release\rbx_multi_manager.exe`.
