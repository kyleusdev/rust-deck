<div align="center">

<img src="frontend/public/icon-512.png" alt="DeckDaemon Logo" width="84" height="84" />

# DeckDaemon

**One binary. Any screen.**

*An ultra-lightweight, self-hosted, single-binary Stream Deck alternative for Windows — built natively in Rust with an embedded 3-pane Host Studio and touch-optimized tablet/mobile PWA.*

<p>
  <a href="https://kyleusdev.github.io/rust-deck/">
    <img src="https://img.shields.io/badge/Website-Live%20Demo-18181b?style=flat-square&labelColor=09090b" alt="Live Website" />
  </a>
  <a href="https://www.rust-lang.org/">
    <img src="https://img.shields.io/badge/Rust-Axum%20%2B%20Tokio-18181b?style=flat-square&labelColor=09090b&logo=rust&logoColor=white" alt="Rust" />
  </a>
  <img src="https://img.shields.io/badge/Binary-3.67%20MB%20single%20exe-18181b?style=flat-square&labelColor=09090b" alt="3.67 MB single executable" />
  <img src="https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20x64-18181b?style=flat-square&labelColor=09090b" alt="Windows 10/11 x64" />
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/License-MIT-18181b?style=flat-square&labelColor=09090b" alt="MIT License" />
  </a>
</p>

<p>
  <a href="https://kyleusdev.github.io/rust-deck/"><strong>Live Website &amp; Preview</strong></a>
  &nbsp;·&nbsp;
  <a href="docs/ARCHITECTURE.md">Architecture</a>
  &nbsp;·&nbsp;
  <a href="docs/PERFORMANCE.md">Benchmarks</a>
  &nbsp;·&nbsp;
  <a href="CHANGELOG.md">Changelog</a>
  &nbsp;·&nbsp;
  <a href="https://github.com/kyleusdev/rust-deck/issues">Issues</a>
</p>

<br />

<img src="https://kyleusdev.github.io/rust-deck/og-preview.png" alt="DeckDaemon Tablet Deck Preview" width="100%" />

</div>

---

## Why DeckDaemon

Dedicated USB macro pads lock you into proprietary hardware and heavy Electron / .NET host software. **DeckDaemon** compiles its Rust Win32/Axum daemon, touch-optimized React + TypeScript PWA, and 3-pane Host Studio directly into a single **`3.67 MB`** Windows executable (`deck-daemon.exe`) via `rust-embed` — delivering `25.1 MB` idle private RAM, **`0.000%` idle CPU** with zero clients connected, and **`0.15 ms`** p50 WebSocket action latency over your local network.

## Features

### 3-Pane Host Studio (`/setup`) & Touch PWA (`/`)
- **Single Native `.exe` Binary:** Zero Electron, zero WebView2, zero .NET runtime. Runs silently in the Windows system tray and serves both `/` (tablet/phone deck) and `/setup` (desktop visual editor) on port `8787`.
- **Visual Drag-and-Drop Editor:** Left **Profile & Nested Folder Tree**, center **Grid Canvas** (move, swap, resize tiles, click empty slots to add, double-click folders to drill in with breadcrumbs), and a live **Tile Inspector**.
- **Profiles, Nested Folders & Active Window Auto-Switching:** Unlimited profiles (`Desk`, `Dev / AI`, `Gaming`, or custom) with `2×2`–`8×6` grids, arbitrarily nested folders (automatic `Back` tile in slot `0,0`), and a native Win32 foreground watcher (`GetForegroundWindow` + `QueryFullProcessImageNameW`) paired with a 1-tap **Pin / Lock** toggle.
- **Reactive Dynamic `{variables}` Engine:** Interpolate live tokens (`{sys.cpu}`, `{sys.ram}`, `{sys.gpu}`, `{sys.gpu_temp}`, `{net.down}`, `{net.up}`, `{game.name}`, `{audio.device}`, `{audio.volume}`, `{discord.mute}`, `{media.title}`, `{weather.temp}`, `{ai.<id>.status}`, plus custom variables) into any tile label, sublabel, or conditional highlight rule.

### Native Windows Audio, Telemetry & Integrations
- **WASAPI Master & Per-App Volume Mixer (`audio.rs`):** Event-driven Master volume/mute, per-app session faders (`IAudioSessionManager2`) targeting `Master`, `Specific App` (`Discord.exe`, `chrome.exe`, games), or dynamic `Focused App`, plus 1-tap **Audio Output Switching** (`IPolicyConfig`) across Headphones, Speakers, and Monitor Audio.
- **Discord Local Named-Pipe IPC (`discord.rs`):** Direct connection to `\\?\pipe\discord-ipc-0..9` with OAuth2 token persistence, automatic refresh, real-time `VOICE_SETTINGS_UPDATE` sync, and customizable hotkey fallback (`F13` / `F14`).
- **System & Game Performance Telemetry (`telemetry.rs`):** Live CPU %, RAM GB/%, Network Down/Up, GPU % / Temp / VRAM via dynamic `nvml.dll` (NVIDIA) and Windows PDH counters (AMD/Intel), plus fullscreen game detection and history sparklines.
- **Windows SMTC Media (`media.rs`):** Live track metadata, hashed cover art (`/api/media/cover`), and Play/Pause/Next/Prev controls synced with Sona and any Windows media player.

### AI Agent Monitors, Macros & Developer Workflow
- **AI Agent Monitors (`ai.rs`):** Monitor local coding agents (`Antigravity`, `Claude Code`, `Gemini CLI`, `OpenCode`), OpenAI/Anthropic rate limits, local CLI commands, or custom REST JSON endpoints.
- **Clipboard Prompt Injector & Workspace Launcher:** Safely saves clipboard → writes prompt → sends `Ctrl+V` (+ optional `Enter`) → restores clipboard, alongside 1-tap launchers for Antigravity, VS Code, Cursor, Windows Terminal, and Explorer.
- **Multi-Action Macro Sequences & Utilities:** Reorderable multi-step workflows with per-step `delayMs`, silent hidden PowerShell/CMD execution with live tablet toasts, `SendInput` hotkeys (`F1`–`F24`), native OS file/folder pickers (`rfd`), Open-Meteo weather (zero API key), and CORS-free HTTP/JSON pollers.

### Security, LAN Pairing & Portable Backups
- **Localhost vs. LAN Boundaries:** Host Studio (`/setup`) stays unlocked on `127.0.0.1` while remote LAN tablets authenticate via an optional **4–6 digit PIN**.
- **Instant QR Pairing & Wake Lock:** Auto-detects LAN IP, renders an SVG QR code, and supports iPadOS Safari / Android Chrome standalone Add-to-Home-Screen mode with automatic Screen Wake Lock.
- **Portable Backup Bundles:** Export/import complete layouts, settings, and custom SVG/PNG icons, with automatic zero-crash migration from DeckDaemon v1 `layout.json`.

---

## Measured Performance Baseline

Measured on Windows x64 release builds (see [`docs/PERFORMANCE.md`](docs/PERFORMANCE.md)):

| Metric | Measured Value | Notes |
| :--- | :--- | :--- |
| Standalone executable (`deck-daemon.exe`) | **`3.67 MB`** | Rust daemon + embedded React PWA & Host Studio |
| Idle private RAM (`0` clients) | **`25.12 MB`** | `49.32 MB` working set (`20` threads) |
| Idle CPU (`0` clients) | **`0.000%`** | Polling workers suspend on `Notify` |
| Active RAM (`1` WS client) | **`26.03 MB`** | `+0.91 MB` per connected tablet |
| WebSocket action latency (`p50`) | **`0.15 ms`** | `SET_PROFILE_PIN` / `SWITCH_PROFILE` on localhost/LAN |

---

## Quick Start & Pairing

1. Launch **`deck-daemon.exe`** — it runs silently in the Windows system tray (no console window in release builds).
2. Click the tray icon (or right-click → **Open Host Studio / Pairing QR**) to open `http://127.0.0.1:8787/setup`.
3. Open **Devices & Pairing** and scan the QR code from your tablet or phone on the same Wi-Fi network.
4. Add to Home Screen on iPadOS Safari or Android Chrome for standalone edge-to-edge landscape mode with Screen Wake Lock.

> **Firewall note:** Allow `deck-daemon.exe` on **Private networks** when Windows Defender Firewall prompts so tablets on your LAN can reach port `8787`.

---

## Build From Source

**Prerequisites:** Windows 10 / 11 x64, **Node.js `18+`**, **Rust** (`x86_64-pc-windows-msvc`) + Visual Studio C++ Build Tools.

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

## Discord Local RPC Setup (2 Minutes)

1. Open the [Discord Developer Portal](https://discord.com/developers/applications) → **New Application** (`DeckDaemon`).
2. Under **OAuth2**, copy your **Client ID** and **Client Secret**, add Redirect URI `http://127.0.0.1:8787/api/discord/callback`, and save.
3. In Host Studio (`/setup` → **Integrations** → **Discord Local RPC**), paste both values → **Save All Integrations** → **Authorize in Discord**.
4. Approve the prompt inside desktop Discord. Tokens persist locally in `%APPDATA%\DeckDaemon\config.json`.

---

## Project Layout

```text
rust-deck/
├── Cargo.toml                        # Rust workspace & release size optimizations
├── backend/
│   ├── Cargo.toml
│   ├── build.rs                      # Validates ../frontend/dist for rust-embed
│   └── src/
│       ├── main.rs                   # Entrypoint, Tokio runtime, Win32 tray thread
│       ├── config.rs                 # v3 Profiles/Folders, v1 migration, config.json, autostart
│       ├── protocol.rs               # Strongly typed WebSocket JSON protocol
│       ├── state.rs                  # Shared AppState, variables engine & broadcast channels
│       ├── server.rs                 # Axum REST/WS APIs, multi-action runner, icons, backup, rust-embed
│       ├── tray.rs                   # Windows system tray menu & Win32 message loop
│       └── integrations/
│           ├── ai.rs                 # AI agent monitors, clipboard prompt injector, workspace launcher
│           ├── audio.rs              # WASAPI master + per-app mixer + IPolicyConfig device switcher
│           ├── discord.rs            # Named pipe IPC + OAuth2 + VOICE_SETTINGS_UPDATE
│           ├── media.rs              # Windows SMTC watcher & cover art cache
│           ├── system.rs             # SendInput hotkeys, launcher, silent PowerShell/CMD runner
│           ├── telemetry.rs          # NVML + Windows PDH GPU/VRAM, CPU/RAM/Net, Game Perf
│           ├── weather.rs            # Open-Meteo geocoding & forecast worker
│           └── window.rs             # Active foreground window watcher & profile auto-switch
├── frontend/
│   ├── public/                       # PWA manifest, service worker, icons
│   └── src/
│       ├── store/useDeckStore.ts     # Zustand + auto-reconnecting WebSocket state engine
│       ├── lib/                      # API client, variable interpolator, Wake Lock, icon registry
│       ├── components/               # TopBar, DeckGrid, ToastOverlay, tiles/, studio/
│       └── pages/                    # DeckPage (/) & 3-Pane SetupPage (/setup)
└── docs/                             # Architecture, performance baseline & protocol specs
```

---

## Documentation

- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) — System architecture, module boundaries, and concurrency design
- [`docs/PERFORMANCE.md`](docs/PERFORMANCE.md) — Measured startup, memory, CPU, and WebSocket latency benchmarks
- [`docs/PROTOCOL.md`](docs/PROTOCOL.md) — HTTP REST endpoints and WebSocket message protocol specification

---

## Privacy & Security

- **100% self-hosted & local-first** — DeckDaemon never sends telemetry or relays traffic through cloud servers.
- **Explicit network boundaries** — Host Studio administration (`pick-file`, `pick-folder`, configuration) stays restricted to loopback (`127.0.0.1`), while LAN clients authenticate via optional PIN.
- **Local persistence** — Configurations, layouts, and optional OAuth tokens remain under `%APPDATA%\DeckDaemon\`.

See [`SECURITY.md`](SECURITY.md) for vulnerability reporting and [`CONTRIBUTING.md`](CONTRIBUTING.md) to get involved.

## Disclaimer

DeckDaemon is an independent open-source project and is not affiliated with, endorsed by, or sponsored by Elgato, Discord, Microsoft, NVIDIA, OpenAI, or Anthropic.

## License

Licensed under the [MIT License](LICENSE).
