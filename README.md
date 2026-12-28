<div align="center">

<img src="frontend/public/icon-512.png" alt="DeckDaemon Logo" width="84" height="84" />

# DeckDaemon

Self-hosted Windows Stream Deck daemon in a single Rust binary, with an embedded 3-pane Host Studio (`/setup`) and touch PWA (`/`).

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

`deck-daemon.exe` (`3.67 MB`) packs an Axum + Tokio HTTP/WebSocket server, Win32/COM integrations, and the React + TypeScript PWA (`/`) and 3-pane Host Studio (`/setup`) via `rust-embed` (no Electron, WebView2, or .NET runtime). It listens on port `8787`, starts in the Windows system tray (`#![windows_subsystem = "windows"]`), and suspends polling workers on `tokio::sync::Notify` when no clients are connected.

## Features

### Host Studio (`/setup`) and touch PWA (`/`)
- Visual editor (`/setup`): 3-pane layout with a profile/folder tree, drag-and-drop canvas (move, swap, resize, breadcrumbs), and live tile inspector.
- Profiles and window watcher: custom profiles (`2x2` to `8x6` grids), nested folders (auto `Back` tile at `0,0`), and foreground-window auto-switching (`GetForegroundWindow` / `QueryFullProcessImageNameW`) with Pin/Lock.
- Dynamic `{variables}`: live tokens (`{sys.cpu}`, `{sys.ram}`, `{sys.gpu}`, `{sys.gpu_temp}`, `{net.down}`, `{net.up}`, `{game.name}`, `{audio.device}`, `{audio.volume}`, `{discord.mute}`, `{media.title}`, `{weather.temp}`, `{ai.<id>.status}`, custom vars) in labels, sublabels, and highlight rules.
- Pairing and backups: LAN IP auto-detection with SVG QR code, iPadOS/Android Add to Home Screen with Wake Lock, and portable JSON backups (layouts, settings, custom icons) with v1 `layout.json` migration.

### Native Windows integrations
- WASAPI audio (`audio.rs`): master volume/mute, per-app faders via `IAudioSessionManager2` (Master, specific `.exe`, or focused app), and output switching via `IPolicyConfig`.
- Discord IPC (`discord.rs`): local named-pipe IPC (`\\?\pipe\discord-ipc-0..9`) with OAuth2 token refresh, `VOICE_SETTINGS_UPDATE` sync, and `F13`/`F14` hotkey fallback.
- Telemetry (`telemetry.rs`): CPU, RAM, network, and GPU load/temp/VRAM via dynamic `nvml.dll` (NVIDIA) or PDH counters (AMD/Intel), plus fullscreen game detection and sparklines.
- SMTC media (`media.rs`): track metadata, hashed cover art (`/api/media/cover`), and transport controls synced with [Sona](https://github.com/kyleusdev/sona) and other Windows players.

### AI agents, macros, and workflow
- AI monitors (`ai.rs`): `Claude Code`, `Gemini CLI`, `OpenCode`, `Antigravity`, OpenAI/Anthropic rate limits, local CLI commands, and custom REST JSON endpoints.
- Prompt injector and launchers: saves clipboard, pastes via `Ctrl+V` (optional `Enter`), restores clipboard; launchers for Antigravity, VS Code, Cursor, Windows Terminal, and Explorer.
- Macros and utilities: multi-action sequences with per-step `delayMs`, hidden PowerShell/CMD runner with toasts, `SendInput` hotkeys (`F1` to `F24`), `rfd` file/folder pickers, Open-Meteo weather (no API key), and HTTP/JSON pollers.

## Performance

Measured on Windows x64 release builds (see [`docs/PERFORMANCE.md`](docs/PERFORMANCE.md)):

| Metric | Measured | Notes |
| :--- | :--- | :--- |
| Standalone binary (`deck-daemon.exe`) | `3.67 MB` | Rust daemon + embedded React PWA and Host Studio |
| Idle private RAM (`0` clients) | `25.12 MB` | `49.32 MB` working set, 20 threads |
| Idle CPU (`0` clients) | `0.000%` | Polling workers suspend on `Notify` |
| Active RAM (`1` WS client) | `26.03 MB` | `+0.91 MB` over idle (`27.73 MB` at 5 clients) |
| WebSocket action latency (`p50`) | `0.15 ms` | `SET_PROFILE_PIN` on `127.0.0.1:8787` (`0.19 ms` for `SWITCH_PROFILE`) |

## Quick start

1. Build `target\release\deck-daemon.exe` (see [Build from source](#build-from-source)), or grab a release build from [GitHub Releases](https://github.com/kyleusdev/rust-deck/releases) once published, then launch it.
2. Open `http://127.0.0.1:8787/setup` via the system tray icon ("Open Host Studio / Pairing QR").
3. In "Devices & Pairing", scan the QR code from a tablet or phone on the same Wi-Fi network.
4. Add to Home Screen in iPadOS Safari or Android Chrome for fullscreen landscape mode with Wake Lock.

Allow `deck-daemon.exe` on Private networks in Windows Defender Firewall so LAN devices can reach port `8787`.

## Build from source

Requires Windows 10/11 x64, Node.js 18+, Rust (`x86_64-pc-windows-msvc`), and Visual Studio C++ Build Tools.

```powershell
# 1. Build frontend assets into frontend/dist (embedded via rust-embed)
cd frontend
npm install
npm run build
cd ..

# 2. Build the release binary from the workspace root
cargo build --release -p deck-daemon
```

Because `Cargo.toml` at the repo root defines the workspace, the binary lands at `target\release\deck-daemon.exe` relative to the root.

## Discord local RPC setup

1. Create an application (e.g., `DeckDaemon`) in the [Discord Developer Portal](https://discord.com/developers/applications).
2. Under OAuth2, copy the Client ID and Client Secret, add Redirect URI `http://127.0.0.1:8787/api/discord/callback`, and save.
3. In `/setup` (Integrations, Discord Local RPC), paste both values, save, and click "Authorize in Discord".
4. Approve the prompt in desktop Discord. Tokens are stored in `%APPDATA%\DeckDaemon\config.json`.

## Project layout

```text
rust-deck/
├── Cargo.toml                        # Workspace config and release size profile
├── backend/
│   ├── Cargo.toml
│   ├── build.rs                      # Checks ../frontend/dist for rust-embed
│   └── src/
│       ├── main.rs                   # Entrypoint, Tokio runtime, Win32 tray thread
│       ├── config.rs                 # v3 profiles/folders, v1 migration, config.json, autostart
│       ├── protocol.rs               # Typed WebSocket JSON protocol
│       ├── state.rs                  # Shared AppState, variables engine, broadcast channels
│       ├── server.rs                 # Axum REST/WS APIs, multi-action runner, icons, backups, rust-embed
│       ├── tray.rs                   # Windows system tray menu and Win32 message loop
│       └── integrations/
│           ├── ai.rs                 # AI agent monitors, clipboard prompt injector, workspace launcher
│           ├── audio.rs              # WASAPI master/per-app mixer and IPolicyConfig device switcher
│           ├── discord.rs            # Named-pipe IPC, OAuth2, VOICE_SETTINGS_UPDATE
│           ├── media.rs              # Windows SMTC watcher and cover art cache
│           ├── system.rs             # SendInput hotkeys, launcher, hidden PowerShell/CMD runner
│           ├── telemetry.rs          # NVML + PDH GPU/VRAM, CPU/RAM/network, game telemetry
│           ├── weather.rs            # Open-Meteo geocoding and forecast worker
│           └── window.rs             # Active foreground window watcher and profile auto-switch
├── frontend/
│   ├── public/                       # PWA manifest, service worker, icons
│   └── src/
│       ├── store/useDeckStore.ts     # Zustand store and reconnecting WebSocket client
│       ├── lib/                      # API client, variable interpolator, Wake Lock, icon registry
│       ├── components/               # TopBar, DeckGrid, ToastOverlay, tiles/, studio/
│       └── pages/                    # DeckPage (/) and 3-pane SetupPage (/setup)
└── docs/                             # Architecture, performance baseline, and protocol specs
```

## Documentation

- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md): system architecture, module boundaries, and concurrency design
- [`docs/PERFORMANCE.md`](docs/PERFORMANCE.md): startup, memory, CPU, and WebSocket latency benchmarks
- [`docs/PROTOCOL.md`](docs/PROTOCOL.md): HTTP REST endpoints and WebSocket message protocol

## Privacy and security

- Runs locally with no telemetry or cloud relay. Config, layouts, custom icons, and optional Discord OAuth tokens stay in `%APPDATA%\DeckDaemon\`.
- `/setup` and host-only actions (`pick-file`, `pick-folder`, host config) are restricted to `127.0.0.1`; LAN access uses optional PIN auth (4 to 6 digits).
- Enable the PIN on shared Wi-Fi networks, since tiles can run shell commands and send hotkeys.

See [`SECURITY.md`](SECURITY.md) for vulnerability reporting and [`CONTRIBUTING.md`](CONTRIBUTING.md) to contribute.

## Disclaimer

DeckDaemon is an independent open-source project and is not affiliated with, endorsed by, or sponsored by Elgato, Discord, Microsoft, NVIDIA, OpenAI, or Anthropic.

## License

Licensed under the [MIT License](LICENSE).
