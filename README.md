<div align="center">

<p>
  <a href="README.md"><img src="docs/assets/lang-en-active.svg" alt="English" height="34" /></a>&nbsp;&nbsp;<a href="README.pt.md"><img src="docs/assets/lang-pt-inactive.svg" alt="Português" height="34" /></a>
</p>

<br />

<img src="docs/assets/logo.svg" alt="RbxMulti Manager Logo" width="84" height="84" />

# RbxMulti Manager

### Free, Open-Source & Zero-Injection Multi-Instance Roblox Manager for Windows

<p>
  <a href="https://github.com/TheKillerMRM/RbxMulti-Manager/releases/latest"><img src="https://img.shields.io/github/v/release/TheKillerMRM/RbxMulti-Manager?style=flat&labelColor=1e293b&color=10b981&label=Release&logo=github&logoColor=white&cacheSeconds=300" alt="Latest Release" /></a>
  <a href="https://github.com/TheKillerMRM/RbxMulti-Manager/releases"><img src="https://img.shields.io/github/downloads/TheKillerMRM/RbxMulti-Manager/total?style=flat&labelColor=1e293b&color=38bdf8&label=Downloads&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAxNiAxNiIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjEuOCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNOCAydjhtMCAwbC0zLTNtMyAzbDMtM00zIDEzaDEwIi8%2BPC9zdmc%2B&cacheSeconds=300" alt="Total Downloads" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-8b5cf6?style=flat&labelColor=1e293b&logo=opensourceinitiative&logoColor=white" alt="MIT License" /></a>
  <img src="https://img.shields.io/badge/Open_Source-100%25-22c55e?style=flat&labelColor=1e293b&logo=git&logoColor=white" alt="100% Open Source" />
  <br />
  <img src="https://img.shields.io/badge/Platform-Windows_10%2F11-0ea5e9?style=flat&labelColor=1e293b&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAxNiAxNiIgZmlsbD0iI2ZmZiI%2BPHBhdGggZD0iTTEgMWg2LjV2Ni41SDF6bTcuNSAwSDE1djYuNUg4LjV6TTEgOC41aDYuNVYxNUgxem03LjUgMEgxNVYxNUg4LjV6Ii8%2BPC9zdmc%2B" alt="Windows 10/11" />
  <img src="https://img.shields.io/badge/Built_with-Rust-ea580c?style=flat&labelColor=1e293b&logo=rust&logoColor=white" alt="Built with Rust" />
  <img src="https://img.shields.io/badge/Cost-100%25_Free_%E2%80%A2_No_Keys-14b8a6?style=flat&labelColor=1e293b&logo=roblox&logoColor=white" alt="100% Free, No Key Systems" />
  <img src="https://img.shields.io/badge/Safety-Zero_DLL_Injection-6366f1?style=flat&labelColor=1e293b&logo=adguard&logoColor=white" alt="Zero DLL Injection" />
</p>

<p>
  <a href="#-why-use-rbxmulti-manager">Why Use It?</a> •
  <a href="#-download--quick-start">Download</a> •
  <a href="#-interface--features-tab-by-tab">Features</a> •
  <a href="#-security-privacy--safety">Security</a> •
  <a href="#-architecture--tech-stack">Architecture</a> •
  <a href="#-building-from-source">Build</a> •
  <a href="#-faq">FAQ</a> •
  <a href="#-license">License</a>
</p>

</div>

---

## 💡 Why Use RbxMulti Manager?

Almost every Roblox multi-instance or account manager available today comes with the same frustrating catch: **either it is locked behind a paywall, or it forces you through tedious 24-hour key systems** that make you jump through ads and reactivate a new key every single day just to use basic features.

**RbxMulti Manager was built for the community to end that.** Here is why you should switch to it:

- 🌍 **100% Open Source & Auditable:** Every single line of code is publicly available in this repository under the [MIT License](LICENSE). No obfuscation, no hidden payloads, no closed-source black boxes — inspect it, audit it, or compile it yourself anytime.
- 🔓 **100% Free Forever — Zero 24h Key Systems:** No paywalls, no subscriptions, no daily key renewals, no ad-links, and no locked pro tiers.
- 🧩 **One Tool Instead of Five:** Combines multi-account management, multi-instance mutex locking, FPS limiting/unlocking, offline FastFlags & XML editing, humanized Anti-AFK, and a real-time performance HUD into a single lightweight binary.
- 🛡️ **Zero DLL Injection:** Never hooks, patches, or injects into Roblox process memory. Everything runs externally via standard Windows APIs and official Roblox config files.
- ⚡ **Native Rust Speed & Low Footprint:** Built in Rust with an idle-friendly blocking event loop (`Macroquad` + patched `Miniquad`), keeping CPU and GPU overhead near zero so your PC can run more Roblox accounts simultaneously.
- 🔐 **Privacy-First Local Storage:** Session cookies are encrypted locally with **Windows DPAPI**, bound strictly to your Windows user profile, and never leave your PC except to Roblox's official endpoints.

---

## ✨ Feature Overview

| Module | What It Does |
| :--- | :--- |
| **Accounts & Login** | Isolated WebView2 official login, DPAPI-encrypted cookies, circular avatars, groups, batch staggered launches, and per-account Eco/Config profiles. |
| **Multi-Instance Engine** | Native Windows mutex lock (`ROBLOX_singletonEvent` / `ROBLOX_singletonMutex`), auto-detection for Roblox/Bloxstrap/Fishstrap, grid tiling, window highlight, and CPU priority control. |
| **FPS Limiter & Unlocker** | Global and per-account FPS control (`5`–`999` FPS), unlock above 240 FPS, background CPU throttling, and hardware-aware capacity estimator. |
| **Offline Roblox Config** | Live-synced `GlobalBasicSettings_13.xml`, FastFlags (`ClientAppSettings.json`), Dark Mode sync, resolution presets, and reusable configuration profiles. |
| **Humanized Anti-AFK** | Hybrid / Silent / Focus Pulse modes, randomized intervals (`1`–`18 min`), independent per-window timers, active-play guard, and global `F8` trigger. |
| **Performance Monitor & HUD** | Real-time ETW FPS + 1% Low, GPU/CPU/RAM telemetry (`NVML`, `AMD ADL`, `PDH`, `HWiNFO`, `LibreHardwareMonitor`), and drag-and-drop external GDI overlays. |
| **Settings & Self-Updater** | 5 instant languages (`PT`, `EN`, `ES`, `ZH`, `JA`), Start with Windows, System Tray mode, Portable/Installed support, and built-in GitHub Releases updater. |

---

## 📦 Download & Quick Start

Download the latest build from [**GitHub Releases**](https://github.com/TheKillerMRM/RbxMulti-Manager/releases/latest):

| Edition | File | Data Storage | Best For |
| :--- | :--- | :--- | :--- |
| **Installer** | `RbxMultiManager-Setup.exe` | `%APPDATA%\RbxMultiManager` | Standard desktop install with Start Menu shortcuts & automatic updates |
| **Portable** | `RbxMultiManager-Portatil.zip` | `.\data\` (via `portable.flag`) | USB drives, clean folders, or zero-install usage (includes `RbxMultiSensors\`) |

### Quick Start

1. **Install or extract** the release archive and launch `RbxMultiManager.exe`.
2. Open **Accounts & Login** and click **`+ Adicionar Conta`** (`+ Add Account`) to sign in through the isolated official Roblox WebView2 window (or paste a `.ROBLOSECURITY` cookie manually).
3. Ensure **Multi-Instance** is active in the top bar (enabled automatically before batch launches).
4. Select your accounts, pick **Home** or enter a **Place ID / Private Server URL / Job ID**, and click **Launch Selected**.

> [!NOTE]
> **System Requirements:** Windows 10 or Windows 11 (64-bit) and the Microsoft Edge WebView2 Runtime (pre-installed on Windows 11 and updated Windows 10). Administrator privileges are **optional** — only required if you want real-time ETW FPS / 1% Low metrics and low-level CPU/GPU hardware sensors.

---

## 🖥️ Interface & Features (Tab by Tab)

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

## 🛡️ Security, Privacy & Safety

Security and account safety are non-negotiable design principles in RbxMulti Manager:

| Safeguard | Implementation |
| :--- | :--- |
| **No Memory Injection** | Zero DLL injection, zero process patching, and zero game-client hooks. Compatible with Roblox's anti-tamper design. |
| **Local DPAPI Encryption** | `.ROBLOSECURITY` tokens are encrypted via Windows `CryptProtectData` before touching disk (`state.json`) and cannot be decrypted on another user profile or machine. |
| **Isolated Login Sandbox** | WebView2 runs in a fresh temporary profile under `%TEMP%` that is deleted immediately after capturing the session or closing the login window. |
| **Atomic State Persistence** | Configuration updates write to `state.json.tmp` before atomically replacing `state.json`, preventing file corruption on sudden shutdowns. |
| **Secret-Free Backups** | Exporting accounts (`accounts_backup.json`) automatically strips all encrypted and plaintext session cookies. |
| **Non-Destructive Config Rollback** | Per-account launch overrides snapshot existing XML/FastFlags files and restore your original configuration after launch completes. |

---

## 🏗️ Architecture & Tech Stack

### Technology Stack

- **Core:** Rust (`edition = "2021"`), compiled with `opt-level = 3`, `lto = "thin"`, `codegen-units = 1`, `strip = true`
- **UI Engine:** `macroquad` + patched `vendor/miniquad` (blocking event loop with adaptive idle sleep for near-zero idle GPU/CPU usage)
- **Windows Integration:** `windows-sys`, `windows`, `windows-core`, `webview2-com`
- **Networking & Serialization:** `ureq` (TLS HTTP client), `serde` / `serde_json`, `png`
- **Hardware Telemetry Bridge:** Optional `.NET 8` `RbxMultiSensors.exe` sidecar powered by `LibreHardwareMonitorLib` (communicating over `stdout` JSON lines)

### Project Structure

```text
RbxMulti-Manager/
├── build.rs                 # Procedural SDF multi-size .ico generator & Win32 resource embedding
├── Cargo.toml               # Crate dependencies, Windows Win32 feature flags & release profile
├── MECHANICS.md             # Platform & parameter reference specification
├── vendor/miniquad/         # Local miniquad patch for idle-friendly blocking event loop
├── docs/screenshots/        # Tab-by-tab UI showcase images
└── src/
    ├── main.rs              # App state machine, 7 UI tabs, async mpsc workers & main loop
    ├── ui.rs                # Custom immediate-mode widgets, dark theme, SDF icons & CJK fonts
    ├── models.rs            # Serializable state, account profiles, overlay items & presets
    ├── storage.rs           # Portable/Installed path resolution, DPAPI crypto & atomic saves
    ├── win_engine.rs        # Singleton mutex lock, launcher, HWND tiling, Anti-AFK & tray icon
    ├── perf_monitor.rs      # ETW FPS capture, NVML/ADL/PDH/HWiNFO/LHM telemetry & GDI overlays
    ├── roblox_api.rs        # Auth validation, CSRF ticket flow, avatars & theme sync
    ├── roblox_config.rs     # GlobalBasicSettings_13.xml, appStorage.json & ClientAppSettings.json
    ├── web_login.rs         # Isolated WebView2 subprocess for official Roblox login
    ├── updater.rs           # GitHub Releases version check, download & self-replace installer
    └── i18n.rs              # Runtime localization engine (PT, EN, ES, ZH, JA)
```

---

## ⌨️ Keyboard Shortcuts & CLI Flags

### Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `1` – `7` | Switch directly between the 7 tabs (when no input field or modal is focused) |
| `F5` | Refresh Roblox installations, running instances, and account avatars |
| `F8` | **Global hotkey** — trigger an immediate Anti-AFK pulse from anywhere |
| `Esc` | Close active modal or release focus from an active text field |

<details>
<summary><strong>Advanced Command-Line Flags (click to expand)</strong></summary>

<br />

| Flag | Description |
| :--- | :--- |
| `--demo` | Launches a completely sandboxed demonstration mode with simulated accounts, instances, and telemetry (touches zero real user data). |
| `--minimized` | Starts the application hidden directly in the Windows System Tray. |
| `--lang <code\|auto>` | Overrides UI language on startup (`auto`, `pt`, `en`, `es`, `zh`, `ja`). |
| `--tab <0-6>` | Opens directly on a specific tab index (`0` = Accounts … `6` = Settings). |
| `--width <px>` / `--height <px>` | Sets custom initial window dimensions (`320`–`3840` × `400`–`2160`). |
| `--no-elevate` | Skips automatic UAC elevation prompt on startup. |

</details>

---

## 🛠️ Building from Source

### Prerequisites

- **Windows 10 / 11** (64-bit)
- **Rust toolchain** via [rustup.rs](https://rustup.rs/) (`stable-x86_64-pc-windows-msvc`)
- **Visual Studio Build Tools** with the Windows 10/11 SDK (`rc.exe` is used automatically by `build.rs` to embed the application icon)

### Build Commands

```powershell
# 1. Clone the repository
git clone https://github.com/TheKillerMRM/RbxMulti-Manager.git
cd RbxMulti-Manager

# 2. Build the optimized release binary
cargo build --release
```

The compiled executable will be placed at:

```text
target\release\rbx_multi_manager.exe
```

> [!TIP]
> **Portable Mode:** To run your compiled binary in portable mode (storing all configuration and encrypted accounts in a local `data\` folder instead of `%APPDATA%`), simply create an empty file named `portable.flag` in the same folder as the `.exe`.

---

## ❓ FAQ

<details>
<summary><strong>Is RbxMulti Manager safe? Can it get my Roblox account banned?</strong></summary>

RbxMulti Manager is **100% external and never injects DLLs or modifies Roblox memory**. Multi-instance uses Windows' standard named mutex mechanism (`ROBLOX_singletonEvent`), FPS/graphics rely on Roblox's own `GlobalBasicSettings_13.xml` and `ClientAppSettings.json`, overlays are separate layered Windows GDI popups, and login uses Roblox's official authentication ticket flow.

</details>

<details>
<summary><strong>Why does the app ask for Administrator privileges on startup?</strong></summary>

Administrator elevation is only required by Windows for two optional telemetry features:
1. **Real-time ETW FPS & 1% Low** (`DXGI`/`D3D9` Event Tracing for Windows).
2. **Low-level hardware temperature/voltage sensors** via the `LibreHardwareMonitor` bridge.

If you decline elevation or pass `--no-elevate`, account management, multi-instance, FPS limiting, offline config, and Anti-AFK continue to work normally.

</details>

<details>
<summary><strong>Why did Windows SmartScreen or Defender show a warning?</strong></summary>

Independent open-source executables without an expensive commercial code-signing certificate frequently trigger generic "Unknown Publisher" SmartScreen warnings on Windows. Because RbxMulti Manager is fully open-source, you can inspect every line of code in this repository and compile your own binary directly with `cargo build --release`.

</details>

<details>
<summary><strong>Does it work with Bloxstrap or Fishstrap?</strong></summary>

Yes. RbxMulti Manager automatically scans `%LOCALAPPDATA%\Roblox\Versions`, `%LOCALAPPDATA%\Bloxstrap\Versions`, `%LOCALAPPDATA%\Fishstrap\Versions`, and `Program Files` to detect the newest installed `RobloxPlayerBeta.exe`.

</details>

<details>
<summary><strong>How do I migrate my data between Portable and Installed mode?</strong></summary>

Copy `state.json` (and optionally the `avatars\` folder) between `.\data\` and `%APPDATA%\RbxMultiManager`. Note that DPAPI-encrypted cookies remain valid on the **same Windows user account** on the same PC; moving to another PC requires re-authenticating your accounts.

</details>

---

## 🤝 Contributing & Support

Contributions, bug reports, translations, and feature ideas are always welcome!

1. **Found a bug or have an idea?** Open an issue on [GitHub Issues](https://github.com/TheKillerMRM/RbxMulti-Manager/issues).
2. **Want to contribute code?** Fork the repo, create a feature branch (`git checkout -b feat/my-feature`), commit your changes, and open a Pull Request.

---

## 📄 License

**RbxMulti Manager** is **100% open-source** software released under the [**MIT License**](LICENSE). You are free to use, study, modify, compile, and distribute it while retaining the original license notice.

---

## ⚠️ Disclaimer

> This project is an independent, community-built open-source tool and is **not affiliated with, endorsed by, sponsored by, or associated with Roblox Corporation**. "Roblox" and related trademarks are the property of Roblox Corporation.

---

<div align="center">

If **RbxMulti Manager** saved you from paywalls or 24-hour key systems, consider giving the repository a ⭐ **Star** on GitHub!

<p>
  <a href="#rbxmulti-manager">⬆️ Back to Top</a> •
  <a href="https://github.com/TheKillerMRM/RbxMulti-Manager/releases/latest">📦 Latest Release</a> •
  <a href="README.pt.md">🇵🇹 Ler em Português</a>
</p>

</div>
