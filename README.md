# DeckDaemon v3.0

An ultra-lightweight, self-hosted, single-binary Stream Deck alternative for Windows вЂ” built natively in Rust with an embedded Macro Deck 3-grade Host Studio and touch-optimized tablet/mobile Progressive Web App (PWA).

## Architecture & Highlights

- **Single Native `.exe` Binary:** The entire React + TypeScript + Tailwind PWA and 3-pane Host Studio are compiled and baked directly into `deck-daemon.exe` via `rust-embed`. Zero Electron, zero WebView2, zero .NET runtime, minimal RAM footprint, and `0%` idle CPU when no clients are connected.
- **3-Pane Host Studio (`/setup`):**
  - Left sidebar with navigation and live **Profile & Nested Folder Tree**.
  - Center **Drag-and-Drop Deck Grid Canvas** (move, swap, corner resize `в¤ў`, click empty slot to add, double-click folder tiles to drill in with breadcrumbs).
  - Context-aware **Right Inspector** with live tile preview, Quick AI & Dev Presets, **Multi-Action Macro Sequence Builder** (reorderable steps with per-step `delayMs`), clickable `{variable}` chips, conditional dynamic states, searchable Lucide icons, and custom SVG/PNG icon uploads.
- **Profiles, Nested Folders & Active Window Auto-Switching:**
  - Unlimited profiles (`Desk`, `Dev / AI`, `Gaming`, or custom) with independent grid dimensions (`2Г—2` up to `8Г—6`), multiple pages, and arbitrarily nested folders (automatic `Back` tile in slot `0,0`).
  - Native Win32 foreground window watcher (`GetForegroundWindow` + `QueryFullProcessImageNameW`) automatically switches profiles when bound apps/games (`Antigravity.exe`, `Code.exe`, `cs2.exe`, etc.) gain focus, paired with a 1-tap **Pin / Lock** toggle in the tablet top bar.
- **Reactive Dynamic Variables Engine:**
  - Live variables (`{sys.cpu}`, `{sys.ram}`, `{sys.gpu}`, `{sys.gpu_temp}`, `{net.down}`, `{net.up}`, `{game.name}`, `{audio.device}`, `{audio.volume}`, `{discord.mute}`, `{media.title}`, `{weather.temp}`, `{ai.<id>.status}`, plus persisted custom variables) can be interpolated into any tile label/sublabel or bound to conditional highlight rules.
- **Built-In Native Windows & AI Integrations:**
  - **AI Agent Monitors & Developer Workflow (`ai.rs`):** Monitor local coding agents (`Antigravity`, `Claude Code`, `Gemini CLI`, `OpenCode`), OpenAI/Anthropic rate limits & quotas, local CLI commands, or custom REST JSON endpoints. Includes **AI Prompt Injector** (saves clipboard в†’ writes prompt в†’ `Ctrl+V` в†’ optional `Enter` в†’ restores clipboard) and **Workspace Launcher** (Antigravity, VS Code, Cursor, Windows Terminal, Explorer).
  - **Advanced Windows Audio (`audio.rs`):** Event-driven WASAPI Master Volume & Mute, **Per-App Volume Mixer (`IAudioSessionManager2`)** supporting `Master`, `Specific App` (`Discord.exe`, `chrome.exe`, games), and dynamic `Focused App` volume control, plus 1-tap **Audio Output Device Switcher (`IPolicyConfig`)** to cycle Headphones / Speakers / Monitor Audio.
  - **System & Game Performance Telemetry (`telemetry.rs`):** CPU %, RAM GB/%, Network Down/Up speed, GPU Utilization % & Temperature & VRAM (dynamic `nvml.dll` for NVIDIA + Windows English PDH counters fallback for AMD/Intel), and fullscreen active game detection with live history sparkline.
  - **Discord Local IPC (`discord.rs`):** Direct Windows Named Pipe RPC (`\\?\pipe\discord-ipc-0..9`) with OAuth2 token persistence, automatic token refresh, real-time `VOICE_SETTINGS_UPDATE` sync, and customizable hotkey fallback (`F13`/`F14`).
  - **Windows SMTC Media (`media.rs`):** Live track metadata, hashed album art (`/api/media/cover`), and Play/Pause/Next/Prev controls across any media app.
  - **OS Utilities & Lifestyle Widgets:** Native OS File & Folder picker dialogs (`rfd`) in `/setup`, silent hidden PowerShell/CMD script runner with live tablet toast output, `SendInput` hotkeys (`F1`вЂ“`F24`, combos, media keys), URL launcher, Clock & Date widget, **Open-Meteo Weather widget** (zero API key), and CORS-free Custom HTTP / JSON Poller & Webhook widget.
- **Security, Pairing, Migration & Backup:**
  - Optional 4вЂ“6 digit LAN PIN (localhost stays unlocked for PC Studio), LAN IP auto-detection + SVG QR code, portable Backup Bundle Export/Import (`layout` + settings + custom icons), and automatic zero-crash migration from DeckDaemon v1 `layout.json`.

---

## Build From Source

Prerequisites:
- **Node.js** 18+
- **Rust** toolchain (`x86_64-pc-windows-msvc`) + Visual Studio C++ Build Tools

```powershell
# 1. Build the embedded PWA & Host Studio frontend
cd frontend
npm install
npm run build

# 2. Compile the standalone single-binary release executable
cd ..\backend
cargo build --release
```

Output binary:

```text
target\release\deck-daemon.exe
```

---

## Quick Start & Pairing

1. Launch `deck-daemon.exe` вЂ” it runs silently in the Windows system tray (no console window in release builds).
2. Click the tray icon (or right-click в†’ **Open Host Studio / Pairing QR**) to open `http://127.0.0.1:8787/setup`.
3. Open **Devices & Pairing** and scan the QR code from your tablet or phone on the same Wi-Fi network.
4. Add to Home Screen (iPadOS Safari / Android Chrome) for standalone edge-to-edge landscape mode with automatic Screen Wake Lock.

> **Firewall note:** Allow `deck-daemon.exe` on **Private networks** when Windows Defender Firewall prompts so tablets on your LAN can connect to port `8787`.

---

## Discord Local RPC Setup (2 Minutes)

1. Open the [Discord Developer Portal](https://discord.com/developers/applications) в†’ **New Application** (`DeckDaemon`).
2. Go to **OAuth2**:
   - Copy **Client ID** and **Client Secret**.
   - Add Redirect URI: `http://127.0.0.1:8787/api/discord/callback` в†’ **Save Changes**.
3. In Host Studio (`/setup` в†’ **Integrations** в†’ **Discord Local RPC**):
   - Paste Client ID & Client Secret в†’ click **Save All Integrations** в†’ click **Authorize in Discord**.
   - Approve the prompt inside desktop Discord. Tokens persist in `%APPDATA%\DeckDaemon\config.json`.

---

## Project Layout

```text
в”њв”Ђв”Ђ Cargo.toml                        # Rust workspace & release size optimizations
в”њв”Ђв”Ђ backend/
в”‚   в”њв”Ђв”Ђ Cargo.toml
в”‚   в”њв”Ђв”Ђ build.rs                      # Checks ../frontend/dist for rust-embed
в”‚   в””в”Ђв”Ђ src/
в”‚       в”њв”Ђв”Ђ main.rs                   # Entrypoint, Tokio runtime, Win32 tray thread
в”‚       в”њв”Ђв”Ђ config.rs                 # v3 Profiles/Folders, v1 migration, config.json, autostart
в”‚       в”њв”Ђв”Ђ protocol.rs               # Strongly typed WebSocket JSON protocol
в”‚       в”њв”Ђв”Ђ state.rs                  # Shared AppState, variables engine & broadcast channels
в”‚       в”њв”Ђв”Ђ server.rs                 # Axum REST/WS APIs, multi-action runner, icons, backup, rust-embed
в”‚       в”њв”Ђв”Ђ tray.rs                   # Windows system tray menu & Win32 message loop
в”‚       в””в”Ђв”Ђ integrations/
в”‚           в”њв”Ђв”Ђ ai.rs                 # AI agent monitors, clipboard prompt injector, workspace launcher
в”‚           в”њв”Ђв”Ђ audio.rs              # WASAPI master + per-app mixer + IPolicyConfig device switcher
в”‚           в”њв”Ђв”Ђ discord.rs            # Named pipe IPC + OAuth2 + VOICE_SETTINGS_UPDATE
в”‚           в”њв”Ђв”Ђ media.rs              # Windows SMTC watcher & cover art cache
в”‚           в”њв”Ђв”Ђ system.rs             # SendInput hotkeys, launcher, silent PowerShell/CMD runner
в”‚           в”њв”Ђв”Ђ telemetry.rs          # NVML + Windows PDH GPU/VRAM, CPU/RAM/Net, Game Perf
в”‚           в”њв”Ђв”Ђ weather.rs            # Open-Meteo geocoding & forecast worker
в”‚           в””в”Ђв”Ђ window.rs             # Active foreground window watcher & profile auto-switch
в””в”Ђв”Ђ frontend/
    в”њв”Ђв”Ђ public/                       # PWA manifest, service worker, icons
    в””в”Ђв”Ђ src/
        в”њв”Ђв”Ђ store/useDeckStore.ts     # Zustand + auto-reconnecting WebSocket state engine
        в”њв”Ђв”Ђ lib/                      # API client, variable interpolator, Wake Lock, icon registry
        в”њв”Ђв”Ђ components/
        в”‚   в”њв”Ђв”Ђ TopBar.tsx            # Profile switcher, Pin toggle, breadcrumbs, clock, fullscreen
        в”‚   в”њв”Ђв”Ђ DeckGrid.tsx          # Responsive swipeable grid + nested folder view w/ auto Back
        в”‚   в”њв”Ђв”Ђ ToastOverlay.tsx      # Live bottom-center feedback pill
        в”‚   в”њв”Ђв”Ђ tiles/                # Action, Folder, Media, Volume, System/Game, AI, Clock, Weather, HTTP
        в”‚   в””в”Ђв”Ђ studio/               # TileInspector (Multi-Action, presets, icons) & IntegrationsPanel
        в””в”Ђв”Ђ pages/
            в”њв”Ђв”Ђ DeckPage.tsx          # Tablet/Mobile PWA deck view (/)
            в””в”Ђв”Ђ SetupPage.tsx         # 3-Pane Host Studio (/setup)
```

---

## Author

Built by [kyleusdev](https://github.com/kyleusdev) — [github.com/kyleusdev/rust-deck](https://github.com/kyleusdev/rust-deck)
