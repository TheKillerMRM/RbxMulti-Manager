# RbxMulti Manager — Mechanics & Parameters Sheet

> Clean-room implementation built from user requirements. Values derived from public Windows/Roblox platform documentation are noted accordingly; UX timings, defaults, and layout dimensions are marked `estimated`.

## Window & Navigation
- **Default Window Width**: `1180 px` (`estimated`)
- **Default Window Height**: `740 px` (`estimated`)
- **Sidebar Width**: `220 px` (`estimated`)
- **Top Status Bar Height**: `58 px` (`estimated`)
- **Screenshot Capture Frame Target**: `120 frames` (`craft-anything specification`)
- **Tab Shortcuts**: `1` Contas, `2` Multi-Instância, `3` Limitador FPS, `4` Config Roblox, `5` Anti-AFK (`estimated`)
- **Refresh Instances Shortcut**: `F5` (`estimated`)
- **Manual Anti-AFK Pulse Shortcut**: `F8` (`estimated`)

## Account Management & Authentication
- **Integrated Web Login Window**: `540 x 740 px` Microsoft Edge WebView2 isolated session pointed at `https://www.roblox.com/login` (`estimated`)
- **Web Login Cookie Poll Interval**: `800 ms` (`ICoreWebView2CookieManager::GetCookies`) (`estimated`)
- **Cookie Storage Encryption**: Windows DPAPI (`CryptProtectData` / `CryptUnprotectData`) (`public Win32 API`)
- **Auth Validation Endpoint**: `https://users.roblox.com/v1/users/authenticated` (`public Roblox web API`)
- **Auth Ticket Endpoint**: `https://auth.roblox.com/v1/authentication-ticket` (`public Roblox web API`)
- **Bulk Launch Stagger Delay**: `3.0 s` (configurable `1.0 s` – `15.0 s`) (`estimated`)
- **Default Account Groups**: `Principal`, `Farm`, `Alt`, `Teste` (`estimated`)

## Multi-Instance Engine (Windows)
- **Singleton Mutex Name**: `ROBLOX_singletonMutex` (`public Windows/Roblox multi-instance convention`)
- **Singleton Event Name**: `ROBLOX_singletonEvent` (`public Windows/Roblox multi-instance convention`)
- **Roblox Versions Directory**: `%LocalAppData%\Roblox\Versions` (`public Roblox Windows client path`)
- **Instance Scan Interval**: `2.5 s` (`estimated`)
- **Window Grid Tile Padding**: `6 px` (`estimated`)

## FPS Limiter
- **FastFlag Key**: `DFIntTaskSchedulerTargetFps` (`public Roblox ClientAppSettings convention`)
- **High-FPS Unlock Flag**: `FFlagTaskSchedulerLimitTargetFpsTo2402` (`public Roblox ClientAppSettings convention`)
- **Minimum Target FPS**: `15 fps` (`estimated`)
- **Default Target FPS**: `60 fps` (`estimated`)
- **Maximum Target FPS**: `999 fps` (unlimited preset) (`estimated`)
- **FPS Presets**: `15`, `30`, `60`, `120`, `144`, `240`, `999` (`estimated`)

## Offline Roblox Configuration
- **XML Settings Path**: `%LocalAppData%\Roblox\GlobalBasicSettings_13.xml` (`public Roblox Windows client path`)
- **ClientSettings Path**: `%LocalAppData%\Roblox\Versions\<version>\ClientSettings\ClientAppSettings.json` (`public Roblox Windows client path`)
- **Graphics Quality Range**: `1` – `10` (`public Roblox client range`)
- **Master Volume Range**: `0.0` – `1.0` (`public Roblox client range`)
- **Mouse Sensitivity Range**: `0.1` – `4.0` (`public Roblox client range`)
- **Renderer Options**: `Auto`, `D3D11`, `Vulkan`, `OpenGL` (`public Roblox FastFlags`)

## Anti-AFK System
- **Roblox Idle Kick Threshold**: `1200 s` (20 minutes) (`public Roblox platform behavior`)
- **Default Anti-AFK Interval**: `720 s` (12 minutes) (`estimated`)
- **Configurable Anti-AFK Range**: `60 s` – `1080 s` (1 – 18 minutes) (`estimated`)
- **Default Anti-AFK Mode**: `Híbrido (Silencioso + Atividade)` (`estimated`)
- **Default Anti-AFK Key**: `Space` (`estimated`)
- **Key Hold Duration**: `60 ms` (`estimated`)
