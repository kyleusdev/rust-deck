# DeckDaemon — Target System Architecture

## 1. Architectural Principles

1. **Single Native Binary:** One compiled Rust executable (`deck-daemon.exe`, `#![windows_subsystem = "windows"]` in release) embedding the built React/TypeScript PWA via `rust-embed`. Zero Electron, zero WebView2, zero external runtime dependencies.
2. **Low Resource Footprint:** Target `< 35 MB` idle private RAM and `~0%` idle CPU when zero WebSocket clients are connected. All polling workers suspend on `Notify` when idle; hardware integrations prefer event-driven Windows callbacks.
3. **Authoritative Host State:** The Rust daemon owns all persistent layouts, profiles, folders, variables, device sessions, and integration state. Connected browsers/tablets are thin reactive views communicating via versioned REST + WebSocket patches.
4. **Strict Security Boundaries:** Localhost (`127.0.0.1` / `::1`) is the host administration boundary (Studio, file dialogs, dangerous command approval). Remote LAN clients require PIN/pairing authentication and operate within explicit capability boundaries—never exposing an unrestricted shell endpoint.
5. **Honest Capabilities:** Hardware telemetry (GPU, FPS, Disk, Battery) and AI agent providers explicitly declare supported vs. unsupported capabilities and never fabricate data.

---

## 2. High-Level System Diagram

```text
+-----------------------------------------------------------------------------+
|                        DECKDAEMON.EXE (Native Rust)                         |
|                                                                             |
|  +-----------------------+    +------------------------------------------+  |
|  | Main Thread (Win32)   |    | Tokio Multi-Thread Runtime (2 workers)   |  |
|  | - System Tray         |    |                                          |  |
|  | - Native Menu         |    |  +------------------------------------+  |  |
|  | - Graceful Shutdown   |    |  | HTTP & WS Server (Axum + Embed)    |  |  |
|  +-----------+-----------+    |  | /api/v3/*  |  /ws  |  PWA Assets   |  |  |
|              |                |  | Auth | Pairing | RateLimit | CORS  |  |  |
|              v                |  +-----------------+------------------+  |  |
|  +-----------------------+    |                    |                     |  |
|  | App Lifecycle & State |<---+--------------------+                     |  |
|  | - CancellationToken   |    |                                          |  |
|  | - Device Registry     |    |  +----------------+  +----------------+  |  |
|  +-----------+-----------+    |  | Core Domain    |  | Action Engine  |  |  |
|              |                |  | - Profiles     |  | - Registry     |  |  |
|              |                |  | - Folders      |  | - Executor     |  |  |
|              |                |  | - Items/Widgets|  | - MultiAction  |  |  |
|              |                |  | - Variables    |  | - Cancellation |  |  |
|              |                |  | - Event Bus    |  | - Timeouts     |  |  |
|              |                |  +-------+--------+  +-------+--------+  |  |
|              |                |          |                   |           |  |
|              v                |          v                   v           |  |
|  +-----------------------+    |  +------------------------------------+  |  |
|  | Persistence Layer     |    |  | Widget Runtime & Integrations      |  |  |
|  | - Atomic JSON Storage |    |  | - Discord IPC   - SMTC Media       |  |  |
|  | - Versioned Migrations|    |  | - WASAPI Audio  - System Telemetry |  |  |
|  | - Validated Backups   |    |  | - AI Providers  - Weather / HTTP   |  |  |
|  +-----------------------+    |  | - Clock/Timers  - Active Window    |  |  |
|                               |  +-----------------+------------------+  |  |
|                               |                    |                     |  |
|                               |  +-----------------v------------------+  |  |
|                               |  | Isolated Win32 / COM Layer         |  |  |
|                               |  | hotkeys | mouse | process | window |  |  |
|                               |  | wasapi  | nvml  | pdh     | clipbd |  |  |
|                               |  +------------------------------------+  |  |
|                               +------------------------------------------+  |
+-----------------------------------------------------------------------------+
                                      ^
                        HTTPS/HTTP + WebSocket (/ws)
                                      v
      +-------------------------------+-------------------------------+
      |                               |                               |
+-----+------------------+  +---------+--------------+  +-------------+-------+
| Desktop Browser (/setup)|  | Tablet PWA (/)         |  | Phone / 2nd Deck    |
| - 3-Pane Studio Editor |  | - Touch Grid & Folders |  | - Synced Profile    |
| - dnd-kit Grid Canvas  |  | - Live Widgets & Sliders|  | - Independent Nav   |
| - Diagnostics & Backup |  | - Wake Lock + Offline  |  | - PIN Session Auth  |
+------------------------+  +------------------------+  +---------------------+
```

---

## 3. Target Repository Layout

```text
e:\projects\stream deck rust\
├── Cargo.toml
├── Cargo.lock
├── docs/
│   ├── AUDIT.md
│   ├── ARCHITECTURE.md
│   ├── ROADMAP.md
│   ├── PROTOCOL.md
│   └── PERFORMANCE.md
├── backend/
│   ├── Cargo.toml
│   ├── build.rs
│   └── src/
│       ├── main.rs                  # Entrypoint, CLI flags, runtime & tray wiring
│       ├── app.rs                   # AppContext, lifecycle, graceful shutdown coordination
│       ├── config.rs                # Host runtime config, autostart, paths
│       ├── error.rs                 # Typed AppError + HTTP/WS error mapping
│       ├── tray.rs                  # Native Windows system tray
│       ├── server/
│       │   ├── mod.rs               # Router assembly, middleware, embedded assets
│       │   ├── routes.rs            # /api/v3 REST endpoints + legacy compatibility
│       │   ├── websocket.rs         # Per-client WS lifecycle, patch dispatch, heartbeat
│       │   ├── protocol.rs          # Versioned v3 envelope & message definitions
│       │   ├── auth.rs              # PIN auth, pairing tokens, session validation, rate limits
│       │   └── backup.rs            # Export/import archive validation & restore pipeline
│       ├── core/
│       │   ├── mod.rs
│       │   ├── profiles.rs          # Versioned Profile model & validation
│       │   ├── folders.rs           # Nested Folder tree, ordering, cycle detection
│       │   ├── buttons.rs           # Button/Widget item models, multi-state, visibility
│       │   ├── actions.rs           # Action invocation, workflow steps, condition AST
│       │   ├── variables.rs         # Typed reactive variable store & template renderer
│       │   └── events.rs            # Internal typed event bus & device sync state
│       ├── engine/
│       │   ├── mod.rs
│       │   ├── registry.rs          # Typed ActionRegistry + JSON schemas for Studio
│       │   ├── executor.rs          # Action dispatch, validation, timeouts, output vars
│       │   ├── multi_action.rs      # Sequential workflows, delays, branching, loop guards
│       │   ├── scheduler.rs         # Bounded task concurrency & timers/countdowns
│       │   └── cancellation.rs      # Execution IDs & CancellationToken registry
│       ├── widgets/
│       │   ├── mod.rs
│       │   ├── runtime.rs           # Data-driven widget state coordinator
│       │   ├── telemetry.rs         # System & game performance widget data producer
│       │   ├── media.rs             # Media widget data & cover art cache
│       │   ├── clock.rs             # Clock, countdown, stopwatch, timer runtime
│       │   └── http.rs              # Validated HTTP/JSON poller runtime
│       ├── integrations/
│       │   ├── mod.rs
│       │   ├── discord.rs           # Named pipe IPC + OAuth2 + voice state
│       │   ├── audio.rs             # Master, per-app sessions, device switching
│       │   ├── media.rs             # Windows SMTC worker
│       │   ├── weather.rs           # Open-Meteo worker
│       │   ├── ai/
│       │   │   ├── mod.rs           # Provider trait, capability matrix, registry
│       │   │   ├── providers.rs     # Antigravity, Claude, ChatGPT, OpenAI, Gemini, OpenCode
│       │   │   ├── prompt.rs        # Safe clipboard save/paste/restore workflow
│       │   │   └── workspace.rs     # Configured IDE/terminal workspace launcher
│       │   └── applications/
│       │       ├── mod.rs           # Process/window control & focus rule matcher
│       │       └── focus_rules.rs   # Deterministic priority + debounce auto-switcher
│       ├── windows/
│       │   ├── mod.rs
│       │   ├── hotkeys.rs           # SendInput keyboard + global RegisterHotKey manager
│       │   ├── mouse.rs             # Safe Win32 SendInput mouse actions
│       │   ├── process.rs           # Process enumeration, launch, safe arg handling
│       │   ├── window.rs            # Foreground detection, focus, min/max/close
│       │   ├── audio.rs             # Isolated COM/WASAPI + IPolicyConfig FFI wrapper
│       │   └── telemetry.rs         # NVML dynamic loader, PDH counters, Disk, Battery
│       └── persistence/
│           ├── mod.rs
│           ├── storage.rs           # Atomic temp-file + rename persistence + locking
│           └── migration.rs         # v1 -> v3 -> v4 schema migrator + backup + report
└── frontend/
    ├── package.json
    ├── vite.config.ts
    ├── eslint.config.js
    ├── public/
    │   ├── manifest.json
    │   ├── sw.js                    # Offline shell caching service worker
    │   └── icon*.{svg,png}
    └── src/
        ├── app/                     # App router & error boundary
        ├── styles/                  # Centralized Quiet Precision design tokens
        ├── types/                   # Strictly typed v3 protocol & domain models
        ├── services/                # REST v3 client, WebSocket manager, Wake Lock
        ├── stores/                  # Fine-grained Zustand stores (connection, deck, telemetry, studio)
        ├── hooks/                   # Selective variable hooks, keyboard shortcuts, undo/redo
        ├── components/              # Design-system primitives (Modal, Tooltip, ContextMenu, Toast)
        ├── studio/                  # 3-Pane Studio shell, Component Catalog, Diagnostics
        ├── editor/                  # dnd-kit Grid Canvas, Selection, Inspector, Action Builder
        ├── widgets/                 # Data-driven Deck tiles & widgets (memoized)
        └── pages/                   # Dashboard (/), Studio (/setup), Diagnostics
```

---

## 4. Key Subsystem Designs

### 4.1 Versioned Data Model & Persistence (`core/` + `persistence/`)
- **Schema Version (`v4`):**
  - Top-level `WorkspaceDocument { schema_version: 4, revision: u64, active_profile_id, profiles, user_variables, device_settings }`.
  - `Profile`: stable UUID/ID, `name`, `description`, `grid` (`cols`, `rows`, gap), `root_folder_id` (plus multi-page support cleanly mapped), `folders` map, `auto_switch_rules` (with `executable`, `window_title_pattern`, `priority`, `enabled`, `return_on_focus_loss`), `created_at`, `updated_at`.
  - `Folder`: stable ID, `name`, `parent_id`, `order`, optional grid override, ordered `items: Vec<DeckItem>`. Validated on mutation to guarantee **zero circular folder references** and valid bounds.
  - `DeckItem` (Button / Widget / Folder): stable ID, `title`, `icon`, `background`, `text_color`, `position (col, row)`, `span (col_span, row_span)`, `press_actions`, `release_actions`, `toggle_state`, `states` (multi-state appearance), `tooltip`, `require_confirmation`, `disabled`, `visibility_condition`, plus typed `widget_config`.
- **Atomic Persistence:** Write to `<file>.tmp`, flush, and atomically replace target file. Keep pre-migration backups (`layout.v1.bak`, `layout.v3.bak`) and record a structured `MigrationReport`.

### 4.2 Typed Action Engine & Workflows (`engine/`)
- Every action implements a trait registered in `ActionRegistry`, providing:
  - `ActionDefinition { id, name, category, description, input_schema, requires_confirmation, local_only }`.
  - Input validation before execution.
  - Execution under `tokio::time::timeout` + `CancellationToken`.
  - Structured `ActionExecutionResult` (status, duration, error code, output variables).
- **Multi-Action Workflow Runner:**
  - Executes steps sequentially (properly awaiting each step unless explicitly marked async/fire-and-forget), supports `Delay`, `Condition` (`if/else`), `SetVariable`/`IncrementVariable`, bounded nesting depth (`MAX_DEPTH = 4`), bounded step count (`MAX_STEPS = 50`), bounded concurrent workflow runs (semaphore), and cancellation via execution ID.
  - Retains a bounded ring buffer of recent execution traces so users can inspect failures in Studio Diagnostics.

### 4.3 Typed Reactive Variable Engine (`core/variables.rs`)
- Replaces raw `HashMap<String, String>` with typed `VariableValue`: `String`, `Bool`, `Int(i64)`, `Float(f64)`, `DateTime(DateTime<Utc>)`, `Json(serde_json::Value)`.
- Namespaces: `sys.*`, `media.*`, `discord.*`, `audio.*`, `clock.*`, `weather.*`, `window.*`, `ai.*`, `user.*`.
- Emits **delta patches** (`variables.patch` containing only keys whose values actually changed) over WebSocket.
- Frontend uses selector-scoped subscriptions (`useVariable(key)`) so changing `{sys.cpu}` only re-renders widgets referencing `sys.cpu`.

### 4.4 Multi-Device Synchronization & Authoritative State
- Each WebSocket client receives a `device_id` and `client_session_id` tracked in `DeviceRegistry` (name, IP, user agent, connected time, current profile/folder view).
- **Layout Optimistic Concurrency:** `WorkspaceDocument.revision` increments on every persisted layout edit. `PUT /api/v3/workspace` checks `expectedRevision` to prevent silent lost updates when two editors save concurrently, returning `409 Conflict` with the current revision if stale.
- **Per-Device Navigation:** Active folder navigation is local to each device; profile switching supports global sync or per-device manual pin override.

### 4.5 Security & Permission Boundaries
- **Authentication:** Optional 4–6 digit PIN verified via constant-time comparison with sliding-window brute-force rate limiting (e.g., 5 attempts / 60s per IP). Pairing tokens/QR codes support short-lived pairing challenges or PIN session tokens.
- **Permission Separation:**
  - Localhost Studio can configure integrations, open OS file pickers, manage backups, and define approved commands/scripts.
  - Remote LAN devices **cannot** supply arbitrary shell commands over WebSocket; they can only trigger **saved button/action IDs** or explicitly allowlisted safe actions (`MEDIA_*`, `AUDIO_*`, `DISCORD_*`, `SWITCH_PROFILE`, etc.)—preventing compromised LAN devices from abusing the daemon as an RCE bridge.
- **Payload & Archive Hardening:** Explicit Axum body limits (`1 MB` icons, `10 MB` backups, `64 KB` WS frames), strict zip/JSON archive validation with canonical path checks preventing path traversal.
