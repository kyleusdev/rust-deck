# DeckDaemon — API & WebSocket Protocol Specification

This document describes both the **current v3.0 legacy wire format** (audited in Phase 0) and the **target versioned `/api/v3` HTTP + WebSocket v3 envelope protocol** (implemented in Phase 13).

---

## 1. Current Protocol Inventory (Phase 0 Baseline)

### 1.1 Existing HTTP Endpoints
All non-loopback requests require `x-deck-token: <sha256-session-token>` (or `?token=` for `/ws` and `/api/media/cover`) when a LAN PIN is configured.

| Method | Path | Auth Scope | Purpose |
|---|---|---|---|
| `GET` | `/api/health` | Public | Daemon liveness, active WS client count, version |
| `GET` | `/api/auth/status` | Public | Returns `{ pinRequired, authenticated, isLocalhost }` |
| `POST` | `/api/auth/verify` | Public | Verifies 4–6 digit PIN, returns session token |
| `GET` | `/api/media/cover` | Auth | Serves cached SMTC cover art bytes (`?h=<hash>`) |
| `GET` | `/api/setup/info` | Auth | LAN IP, QR SVG, config views (redacts secrets), audio/AI views |
| `POST` | `/api/setup/config` | Auth | Updates port, PIN, autostart, Discord, AI providers, weather, favorite audio |
| `POST` | `/api/setup/discord/authorize` | Auth | Triggers Discord IPC `AUTHORIZE` flow |
| `POST` | `/api/setup/discord/disconnect` | Auth | Clears cached Discord OAuth tokens |
| `GET` | `/api/discord/callback` | Public | Static HTML OAuth redirect target |
| `GET` / `PUT` | `/api/layout` | Auth | Fetch or full-replace `DeckLayout` JSON |
| `POST` | `/api/layout/reset` | Auth | Reset layout to defaults |
| `GET` | `/api/audio/sessions` | Auth | List active per-app WASAPI audio sessions |
| `GET` | `/api/audio/devices` | Auth | List active Windows render devices |
| `POST` | `/api/audio/device` | Auth | Switch or cycle default audio output device |
| `POST` | `/api/system/pick-file` | Loopback only | Native Windows file picker (`rfd`) |
| `POST` | `/api/system/pick-folder` | Loopback only | Native Windows folder picker (`rfd`) |
| `GET` | `/api/weather/search` | Auth | Open-Meteo city geocoding proxy |
| `POST` | `/api/ai/refresh` | Auth | Wake AI worker for immediate poll |
| `GET` / `POST` | `/api/icons` | Auth | List or upload custom SVG/PNG/WebP icon (<= 512 KB) |
| `GET` / `DELETE` | `/api/icons/{name}` | GET: Public / DEL: Auth | Serve or delete custom icon |
| `PUT` / `DELETE` | `/api/variables/{name}` | Auth | Create/update or delete custom variable |
| `GET` / `POST` | `/api/backup/export`, `/import` | Auth | Export or import JSON backup bundle |
| `POST` | `/api/http/poll` | Auth | Server-side HTTP proxy + dot-path JSON extraction |
| `GET` | `/ws` | Auth | Real-time WebSocket upgrade |

### 1.2 Existing WebSocket Messages (Legacy Format)
- **Server → Client:** `{ "type": "<EVENT>", "payload": ... }`
  - `FULL_STATE`, `DISCORD_UPDATE`, `MEDIA_UPDATE`, `AUDIO_UPDATE`, `AUDIO_SESSIONS_UPDATE`, `AUDIO_DEVICES_UPDATE`, `SYSTEM_UPDATE`, `AI_UPDATE`, `WEATHER_UPDATE`, `VARIABLES_UPDATE` (full map), `LAYOUT_UPDATE`, `PROFILE_SWITCH`, `TOAST`, `ACTION_RESULT`.
- **Client → Server:**
  - `{ "type": "ACTION", "payload": { "kind": "...", ... } }`
  - `{ "type": "SET_PROFILE_PIN", "payload": { "pinned": true } }`
  - `{ "type": "SWITCH_PROFILE", "payload": { "profileId": "..." } }`
  - `{ "type": "PING" }`

### 1.3 Identified Protocol Gaps
1. No envelope `version` or correlation `id` on WebSocket frames.
2. No structured `error` frame sent back on invalid payloads or permission denials (invalid JSON is silently dropped).
3. `VARIABLES_UPDATE` retransmits every variable on every tick instead of incremental key patches.
4. `PUT /api/layout` has no optimistic concurrency revision check (`409 Conflict`).
5. Remote clients can send arbitrary `RUN_SCRIPT` / `LAUNCH` / `WEBHOOK` payloads directly over WS rather than invoking persisted server-side item/action references.
6. No explicit device identity registration, heartbeat/pong frame, or workflow cancellation message.

---

## 2. Target Protocol Specification (`/api/v3` & WS Envelope v3)

### 2.1 Versioned WebSocket Envelope
All messages sent over `/api/v3/ws` (and upgraded `/ws?v=3`) MUST use this JSON envelope:

```json
{
  "version": 3,
  "id": "0194f2a8-7c1b-7d2a-8b91-5f3c2d1e0a4b",
  "type": "state.patch",
  "timestamp": "2026-12-26T18:00:00Z",
  "payload": {}
}
```

- `version` (`u8`, required): Must be `3`. Unsupported versions receive `protocol.error` (`PROTOCOL_VERSION_UNSUPPORTED`) and close with code `4001`.
- `id` (`string`, required): UUID/unique correlation identifier. Responses to client requests include `replyTo` matching the request `id`.
- `type` (`string`, required): Namespaced `domain.event` identifier.
- `payload` (`object`, required): Strongly typed schema validated server-side.
- **Frame limits:** Max incoming WS text frame `64 KB`. Rate limit per client connection to protect the event loop.

### 2.2 Server → Client Message Types

| `type` | Payload Summary |
|---|---|
| `session.hello` | `{ deviceId, serverVersion, protocolVersion: 3, role: "admin" \| "device", capabilities }` |
| `session.pong` | `{ serverTime }` |
| `state.snapshot` | Authoritative initial state: `{ revision, workspace, activeProfileId, profilePinned, variables, integrations, devices }` |
| `state.patch` | Incremental domain patch: `{ revision, path, op: "replace" \| "merge" \| "remove", value }` |
| `profile.switched` | `{ profileId, profileName, automatic, reason, pinned, deviceScope }` |
| `variables.patch` | Delta-only typed variables: `{ set: Record<string, TypedVariable>, removed: string[] }` |
| `telemetry.update` | Compact system/game telemetry snapshot (throttled, only while >= 1 client active) |
| `widget.update` | Targeted single-widget runtime state patch: `{ widgetId, state }` |
| `action.started` | `{ executionId, itemId, actionId, stepCount }` |
| `action.result` | `{ executionId, replyTo, itemId, ok, status: "succeeded" \| "failed" \| "cancelled" \| "timeout", errorCode?, message?, outputs? }` |
| `device.presence` | `{ devices: DeviceSummary[] }` |
| `toast.show` | `{ kind: "info" \| "success" \| "warning" \| "error", title, detail? }` |
| `protocol.error` | `{ replyTo?, code, message, retryable }` |

### 2.3 Client → Server Message Types

| `type` | Payload Summary | Permission Boundary |
|---|---|---|
| `session.identify` | `{ deviceId?, name, platform, viewport }` | Authenticated |
| `session.ping` | `{ clientTime }` | Authenticated |
| `item.trigger` | `{ profileId, containerId, itemId, event: "press" \| "release", confirmed?: bool }` | Authenticated (resolves actions server-side!) |
| `action.invoke` | `{ actionId, params, confirmed?: bool }` | Safe allowlisted actions on LAN; full actions on loopback |
| `action.cancel` | `{ executionId }` | Authenticated |
| `widget.interact` | `{ widgetId, command, value }` (e.g., volume drag, media seek, timer start/stop) | Authenticated |
| `profile.select` | `{ profileId }` | Authenticated |
| `profile.pin` | `{ pinned: bool }` | Authenticated |

### 2.4 Standardized Error Codes
- `PROTOCOL_VERSION_UNSUPPORTED`
- `MALFORMED_ENVELOPE`
- `INVALID_PAYLOAD`
- `UNAUTHENTICATED`
- `FORBIDDEN_REMOTE_ACTION`
- `CONFIRMATION_REQUIRED`
- `RATE_LIMITED`
- `CONFLICT_REVISION`
- `NOT_FOUND`
- `TIMEOUT`
- `CANCELLED`
- `INTEGRATION_UNAVAILABLE`
- `INTERNAL_ERROR`

### 2.5 Target REST API Namespace (`/api/v3`)

| Group | Endpoints |
|---|---|
| **Health & Diagnostics** | `GET /api/v3/health`, `GET /api/v3/diagnostics` (loopback: recent action traces, integration health, memory/client stats) |
| **Auth & Pairing** | `GET /api/v3/auth/status`, `POST /api/v3/auth/verify`, `POST /api/v3/pairing/qr`, `GET /api/v3/devices`, `DELETE /api/v3/devices/{id}` |
| **Workspace & Profiles** | `GET /api/v3/workspace`, `PUT /api/v3/workspace` (checks `expectedRevision`), `POST /api/v3/profiles`, `PUT /api/v3/profiles/{id}`, `DELETE /api/v3/profiles/{id}`, `POST /api/v3/profiles/{id}/duplicate` |
| **Folders & Items** | `POST /api/v3/profiles/{pid}/folders`, `PUT /api/v3/profiles/{pid}/folders/{fid}`, `DELETE /api/v3/profiles/{pid}/folders/{fid}` |
| **Action Registry** | `GET /api/v3/actions` (full catalog + JSON schemas), `GET /api/v3/executions` (recent workflow traces), `POST /api/v3/executions/{id}/cancel` |
| **Variables** | `GET /api/v3/variables`, `PUT /api/v3/variables/{name}`, `DELETE /api/v3/variables/{name}` |
| **Integrations** | `GET /api/v3/integrations`, `PUT /api/v3/integrations/config`, `GET /api/v3/audio/devices`, `GET /api/v3/audio/sessions`, `POST /api/v3/audio/device`, `GET /api/v3/ai/providers`, `POST /api/v3/ai/refresh`, `POST /api/v3/discord/authorize`, `POST /api/v3/discord/disconnect`, `GET /api/v3/media/cover`, `GET /api/v3/weather/search` |
| **Assets & Local Pickers** | `GET /api/v3/icons`, `POST /api/v3/icons`, `GET /api/v3/icons/{name}`, `DELETE /api/v3/icons/{name}`, `POST /api/v3/system/pick-file` (loopback), `POST /api/v3/system/pick-folder` (loopback) |
| **Backup & Migration** | `GET /api/v3/backup/export?scope=full\|profile\|folder&id=...`, `POST /api/v3/backup/validate`, `POST /api/v3/backup/import` (requires `confirmOverwrite: true`), `GET /api/v3/migration/report` |

### 2.6 Security Invariants
- Never trust client-supplied permissions or roles; derive `"admin"` vs `"device"` exclusively from `ConnectInfo<SocketAddr>` (loopback vs LAN) + validated auth session.
- Never return API keys, Discord OAuth secrets/tokens, or `authSecret` in any REST or WS response.
- Never execute raw arbitrary shell strings received from a non-loopback WebSocket client.
