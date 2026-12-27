# Changelog

All notable changes to **DeckDaemon** (`rust-deck`) are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [3.0.0] - 2026-12-26

### Added
- **Single-Binary Rust Daemon (`deck-daemon.exe`)**
  - Compiles the Axum HTTP/WebSocket backend, touch-optimized React + TypeScript PWA (`/`), and 3-pane Host Studio (`/setup`) into one `3.67 MB` Windows executable via `rust-embed`.
  - Runs silently in the Windows system tray (`25.12 MB` idle private RAM, `0.000%` idle CPU with 0 clients, `0.15 ms` p50 WS action latency).
- **3-Pane Host Studio (`/setup`) & Touch PWA (`/`)**
  - Live Profile & Nested Folder Tree, drag-and-drop Deck Grid Canvas (`2×2` to `8×6`), and context-aware Tile Inspector with live preview, searchable Lucide icons, and custom SVG/PNG uploads.
  - Unlimited profiles (`Desk`, `Dev / AI`, `Gaming`), arbitrarily nested folders with automatic `Back` tile in slot `0,0`, and Win32 active foreground window auto-switching paired with 1-tap **Pin / Lock**.
  - Reactive dynamic `{variables}` engine interpolating live telemetry, audio, Discord, media, weather, AI, and custom variables into any tile.
- **Native Windows & AI Integrations**
  - **WASAPI Audio (`audio.rs`):** Master volume/mute, per-app session volume mixer (`Master`, `Specific App`, `Focused App`), and 1-tap `IPolicyConfig` output device switcher.
  - **AI Agent Monitors & Workflow (`ai.rs`):** Monitors for `Antigravity`, `Claude Code`, `Gemini CLI`, `OpenCode`, OpenAI/Anthropic, CLI commands, and REST JSON endpoints, plus safe Clipboard Prompt Injector and Workspace Launcher.
  - **Discord Local Named-Pipe IPC (`discord.rs`):** Direct `\\?\pipe\discord-ipc-0..9` RPC with OAuth2 token persistence, automatic refresh, and `VOICE_SETTINGS_UPDATE` sync.
  - **Telemetry & Media (`telemetry.rs`, `media.rs`):** CPU/RAM/Network + NVML/PDH GPU/Temp/VRAM + Game Performance sparklines, and Windows SMTC media controls with hashed cover art caching.
  - **Macros, Utilities & Pairing:** Reorderable Multi-Action sequences with per-step `delayMs`, silent PowerShell/CMD runner, `SendInput` hotkeys, Open-Meteo weather (zero API key), LAN QR pairing, optional 4–6 digit PIN, portable Backup Bundles, and v1 `layout.json` migration.

[3.0.0]: https://github.com/kyleusdev/rust-deck/releases/tag/v3.0.0
