# Contributing to DeckDaemon

Thanks for taking the time to contribute to DeckDaemon (`rust-deck`)!

## Development Setup

- **OS:** Windows 10 / 11 x64
- **Rust:** Stable toolchain (`x86_64-pc-windows-msvc`) + Visual Studio C++ Build Tools
- **Node.js:** `18+` (for `frontend/` PWA and Host Studio)

## Running Locally

```powershell
# 1. Install and build the embedded React PWA & Host Studio
cd frontend
npm install
npm run typecheck
npm run build

# 2. Check and build the Rust daemon
cd ..\backend
cargo fmt --all -- --check
cargo check --all-targets
cargo test
cargo build --release
```

## Engineering Invariants

Please preserve these core DeckDaemon principles when submitting changes:

1. **Single native binary:** All frontend assets must compile cleanly into `frontend/dist` for `rust-embed` with zero external runtime dependencies (no Electron, WebView2, or .NET).
2. **Zero-drag idle runtime:** Background polling tasks (telemetry, window watcher, AI monitors) must suspend cleanly via `Notify` when `0` WebSocket clients are connected.
3. **Strict localhost vs. LAN security boundaries:** Host administration endpoints (`pick-file`, `pick-folder`, configuration changes) remain restricted to loopback (`127.0.0.1` / `::1`), and remote LAN actions must honor PIN authentication and never expose arbitrary unrestricted remote command execution.
4. **Honest hardware telemetry:** Report real OS/driver values (`nvml.dll`, Windows PDH, WASAPI, SMTC) and clearly mark unsupported sensors rather than fabricating metrics.
5. **Zero telemetry & no committed secrets:** Never add analytics, cloud relays, or hardcoded OAuth client secrets/tokens.

## Submitting a Pull Request

1. Fork the repository and create a descriptive feature or fix branch.
2. Verify `npm run build` (in `frontend/`) and `cargo fmt --all -- --check` + `cargo check` (in `backend/`) pass cleanly.
3. Open a pull request describing what changed, why, and how it was tested on Windows / tablet PWA.
