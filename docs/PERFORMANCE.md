# DeckDaemon — Phase 0 Performance Baseline

**Measured:** 2026-12-26  
**Host Environment:** Windows x64, 12 logical CPU cores  
**Measured Artifact:** Release build of intact DeckDaemon v3.0 baseline (`commit d99a88c`, compiled in `%TEMP%\rust-deck-audit` so Phase 0 made zero modifications to workspace application code).

---

## 1. Binary & Embedded Frontend Footprint

| Metric | Measured Value | Target Budget |
|---|---|---|
| Standalone Executable (`deck-daemon.exe`) | **3.67 MB** (`3,851,264` bytes) | < 6 MB |
| Embedded HTML (`dist/index.html`) | `1.41 kB` (`0.62 kB` gzip) | < 5 kB |
| Embedded CSS (`dist/assets/*.css`) | `41.21 kB` (`8.23 kB` gzip) | < 80 kB |
| Embedded JS (`dist/assets/*.js`) | `327.69 kB` (`89.30 kB` gzip) | < 500 kB (code-split Studio from Deck) |
| Vite Production Build Time | `2.02 s` (`1,615` modules) | < 5 s |
| Cargo Release Build Time (clean) | `2m 04s` (`392` locked crates) | Shrink via crate deduplication |

### Notable Dependency Duplication (`Cargo.lock`)
The audit identified duplicate major crate versions compiled into the workspace (`windows` `0.57` & `0.58`, `windows-core` `0.57`/`0.58`/`0.62`, `windows-sys` `0.59`/`0.61`/`0.101`, `sha2` `0.10` & `0.11`, `base64` `0.22` & `0.23`, `thiserror` `1.0` & `2.0`). Consolidating versions in Phase 16 will reduce both compile time and binary size.

---

## 2. Startup, Memory & CPU Baseline

| Metric | Measured Value | Methodology & Notes |
|---|---|---|
| **Cold Startup Time** (launch → `GET /api/health` 200) | **667.3 ms / 812.4 ms / 1,608.9 ms** (median **812.4 ms**) | 3 consecutive cold starts via PowerShell `Start-Process` + 15ms polling loop (includes Win32 tray init, WASAPI COM init, SMTC init, and PowerShell `Invoke-WebRequest` overhead). |
| **Idle RAM (0 clients)** | **25.12 MB** Private / `49.32 MB` Working Set (`20` threads) | Measured 5s after startup with 0 WS clients connected. |
| **Idle CPU (0 clients)** | **0.000% total** (`0.00 ms` processor time over 10s window) | Telemetry, Window watcher, and AI worker suspend on `Notify`. SMTC (3s) & WASAPI (4s) still wake periodically but consumed `< 15.6 ms` OS timer quantum. |
| **Active RAM (1 WS client)** | **26.03 MB** Private (`+0.91 MB`) / `50.73 MB` Working Set | 1 live WS client receiving `FULL_STATE` + telemetry updates. |
| **Active RAM (5 WS clients)** | **27.73 MB** Private (`+2.61 MB`, ~**0.52 MB/client**) / `51.90 MB` Working Set | 5 concurrent live WS clients during active telemetry broadcast. |
| **CPU During Telemetry (1 client, initial 8s)** | **0.098% total** (`1.17%` of 1 core; `93.75 ms` CPU over 8s) | Includes initial `sysinfo` process table scan for AI monitors + 2s telemetry ticks + 450ms window poll + 500ms SMTC poll + 1.2s WASAPI session refresh. |
| **CPU During Telemetry (5 clients, steady 8s)** | **0.049% total** (`0.59%` of 1 core; `46.88 ms` CPU over 8s) | Steady-state broadcast across 5 clients (`75` frames / `42.7 KB` total over 11s). |

---

## 3. HTTP & WebSocket Action Execution Latency

Measured via Node.js raw HTTP / WebSocket client against `127.0.0.1:8787`:

| Operation | Samples | Min (ms) | p50 (ms) | p95 (ms) | Max (ms) | Mean (ms) |
|---|---:|---:|---:|---:|---:|---:|
| `GET /api/health` | 20 | 0.18 | **0.31** | 6.65 | 6.65 | 0.66 |
| `GET /api/layout` | 10 | 0.29 | **0.39** | 0.65 | 0.65 | 0.40 |
| `GET /api/setup/info` (includes QR SVG) | 5 | 3.52 | **4.19** | 4.61 | 4.61 | 4.08 |
| `GET /api/audio/sessions` | 5 | 62.54 | **62.83** | 76.82 | 76.82 | 66.70 |
| WS Connect + `FULL_STATE` (`23–25 KB`) | 3 | 34.84 | **39.42** | 40.83 | 40.83 | 38.36 |
| WS `SET_PROFILE_PIN` → `PROFILE_SWITCH` | 20 | 0.11 | **0.15** | 0.67 | 0.67 | 0.19 |
| WS `SWITCH_PROFILE` → `PROFILE_SWITCH` | 20 | 0.15 | **0.19** | 0.80 | 0.80 | 0.22 |
| WS `WEBHOOK` (localhost `/api/health`) → `ACTION_RESULT` | 15 | 0.20 | **0.29** | 0.83 | 0.83 | 0.31 |

### WebSocket Broadcast Bandwidth Breakdown (Live Telemetry)
- Initial `FULL_STATE` frame: **23,179 – 25,299 bytes** (contains entire layout JSON + all profiles + all state).
- Every 2-second telemetry tick sends **two** separate frames:
  - `SYSTEM_UPDATE`: **419 – 422 bytes**
  - `VARIABLES_UPDATE`: **726 – 729 bytes** (re-sends the **entire** variables `HashMap`, even though only `sys.cpu`/`net.*` changed!)
- Over 11 seconds with 5 clients: `75` total messages (`42,710 bytes`), of which `VARIABLES_UPDATE` accounts for **~63% of broadcast traffic**.

---

## 4. UI Rendering Baseline

Verified in live browser render against `http://127.0.0.1:8787`:

| View | HTTP Status | DOM Elements (`locator('*')`) | Console Errors | Static Bundle |
|---|---|---|---|---|
| Deck Dashboard (`/`) | `200` | **215** | `0` | Single monolithic bundle (`327.7 kB` JS / `41.2 kB` CSS) |
| Host Studio (`/setup`) | `200` | **860** | `0` | Loaded eagerly in same bundle as `/` |

### Instrumentation Note & Known Frontend Bottlenecks
- **Limitation:** The built-in sandboxed browser inspection tool executes in an isolated Worker without guest-page `page.evaluate`, so exact browser `FCP`, `usedJSHeapSize`, and 60fps `requestAnimationFrame` frame-drop counters could not be captured directly in Phase 0. These will be captured via a dedicated Playwright/CDP profiling pass in Phase 16/17.
- **Code-verified UI bottlenecks to address in Phases 3, 7, 9, 16:**
  1. **Unnecessary Tile Re-renders:** `ActionTile` subscribes to the entire `variables` object (`useDeckStore((s) => s.variables)`). Because `VARIABLES_UPDATE` replaces the whole object every 2 seconds, **every `ActionTile` on the deck re-renders every 2 seconds** even if it uses zero variables.
  2. **No Route Code-Splitting:** Tablet clients opening `/` download the entire Studio editor (`SetupPage.tsx` + `TileInspector.tsx` + `IntegrationsPanel.tsx`, ~4,000 LOC) eagerly. Lazy-loading `/setup` via `React.lazy` will cut tablet JS download & parse cost by >50%.
  3. **No Asset Compression / ETag:** `static_asset_handler` serves uncompressed embedded assets without `Cache-Control: immutable` on hashed `/assets/*` files.

---

## 5. High-Impact Optimization Targets (Phases 7, 10, 13, 16)

1. **Replace `VARIABLES_UPDATE` full-map broadcast with delta `variables.patch`:** Expected **60–80% reduction** in steady-state WS bandwidth + eliminates full-grid React re-renders.
2. **Remove `60 ms` hardcoded `sleep()` in `/api/audio/sessions` and `/api/audio/devices`:** Replace with request/oneshot-reply or immediate read of cached WASAPI snapshot (`62.8 ms` → `< 2 ms`).
3. **Eliminate idle wakeups in `media.rs` (3s) and `audio.rs` (4s):** Suspend SMTC polling when `client_count() == 0` and use `IMMNotificationClient` for event-driven Windows audio device hotplug.
4. **Route-level code-splitting + immutable caching headers** for hashed `/assets/*` files so tablet PWA loads faster and caches cleanly in the service worker.
5. **Deduplicate `Cargo.lock` dependencies** (align `windows`, `sha2`, `base64`, `thiserror`) to keep `deck-daemon.exe` compact as new features are added.
