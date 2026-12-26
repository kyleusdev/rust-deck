use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        ConnectInfo, Path as AxumPath, Query, State,
    },
    http::{header, HeaderMap, HeaderName, HeaderValue, Method, StatusCode, Uri},
    response::{Html, IntoResponse, Response},
    routing::{delete, get, post, put},
    Json, Router,
};
use base64::Engine as _;
use chrono::Utc;
use futures_util::{SinkExt, StreamExt};
use qrcode::render::svg;
use qrcode::QrCode;
use rust_embed::Embed;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::future::Future;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;
use tracing::{debug, info, warn};

use crate::config::{
    compute_session_token, config_dir, constant_time_eq, default_layout, icons_dir,
    is_autostart_enabled, save_config, save_layout, set_autostart_enabled, AiProviderConfig,
    DeckLayout, MacroStep, TileActionConfig, WeatherConfig, LAYOUT_SCHEMA_VERSION,
};
use crate::integrations::ai::{inject_ai_prompt, open_workspace};
use crate::integrations::audio::AudioCommand;
use crate::integrations::discord::DiscordCommand;
use crate::integrations::media::MediaCommand;
use crate::integrations::system::{launch_target, run_silent_script, send_hotkey, shell_open};
use crate::integrations::weather::search_locations;
use crate::protocol::{
    ActionResultPayload, AudioDeviceInfo, AudioSessionInfo, ClientAction, ClientMessage,
    DiscordState, ProfileSwitchPayload, ServerMessage,
};
use crate::state::AppState;

#[derive(Embed)]
#[folder = "../frontend/dist"]
struct FrontendAssets;

pub fn build_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/ws", get(ws_handler))
        .route("/api/health", get(health_handler))
        .route("/api/media/cover", get(media_cover_handler))
        .route("/api/auth/status", get(auth_status_handler))
        .route("/api/auth/verify", post(auth_verify_handler))
        .route("/api/setup/info", get(setup_info_handler))
        .route("/api/setup/config", post(setup_update_config_handler))
        .route("/api/setup/discord/authorize", post(discord_authorize_handler))
        .route("/api/setup/discord/disconnect", post(discord_disconnect_handler))
        .route("/api/discord/callback", get(discord_callback_handler))
        .route("/api/layout", get(get_layout_handler))
        .route("/api/layout", put(put_layout_handler))
        .route("/api/layout/reset", post(reset_layout_handler))
        .route("/api/audio/sessions", get(audio_sessions_handler))
        .route("/api/audio/devices", get(audio_devices_handler))
        .route("/api/audio/device", post(audio_switch_device_handler))
        .route("/api/system/pick-file", post(pick_file_handler))
        .route("/api/system/pick-folder", post(pick_folder_handler))
        .route("/api/weather/search", get(weather_search_handler))
        .route("/api/ai/refresh", post(ai_refresh_handler))
        .route("/api/icons", get(list_icons_handler))
        .route("/api/icons", post(upload_icon_handler))
        .route("/api/icons/{name}", get(get_icon_handler))
        .route("/api/icons/{name}", delete(delete_icon_handler))
        .route("/api/variables/{name}", put(set_variable_handler))
        .route("/api/variables/{name}", delete(delete_variable_handler))
        .route("/api/backup/export", get(backup_export_handler))
        .route("/api/backup/import", post(backup_import_handler))
        .route("/api/http/poll", post(http_poll_handler))
        .fallback(static_asset_handler)
        .with_state(state)
}

pub fn detect_lan_ip() -> String {
    local_ip_address::local_ip()
        .map(|ip| ip.to_string())
        .unwrap_or_else(|_| "127.0.0.1".to_string())
}

pub fn generate_qr_svg(url: &str) -> String {
    match QrCode::new(url.as_bytes()) {
        Ok(code) => code
            .render::<svg::Color>()
            .min_dimensions(220, 220)
            .quiet_zone(true)
            .dark_color(svg::Color("#F4F4F5"))
            .light_color(svg::Color("#111114"))
            .build(),
        Err(_) => String::new(),
    }
}

fn is_loopback(addr: &SocketAddr) -> bool {
    addr.ip().is_loopback()
}

fn extract_header_token(headers: &HeaderMap) -> Option<String> {
    headers
        .get("x-deck-token")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
}

async fn is_authorized(state: &AppState, addr: &SocketAddr, token: Option<&str>) -> bool {
    if is_loopback(addr) {
        return true;
    }
    let cfg = state.config.read().await;
    match cfg.pin.as_deref().map(str::trim).filter(|p| !p.is_empty()) {
        None => true,
        Some(pin) => {
            let expected = compute_session_token(pin, &cfg.auth_secret);
            token.map(|t| constant_time_eq(t, &expected)).unwrap_or(false)
        }
    }
}

async fn health_handler(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "online",
        "clients": state.client_count(),
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

#[derive(Deserialize)]
struct CoverQuery {
    #[allow(dead_code)]
    h: Option<String>,
    token: Option<String>,
}

async fn media_cover_handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(query): Query<CoverQuery>,
) -> Response {
    let token = query.token.or_else(|| extract_header_token(&headers));
    if !is_authorized(&state, &addr, token.as_deref()).await {
        return StatusCode::UNAUTHORIZED.into_response();
    }

    let guard = state.cover_art.read().await;
    if let Some(ref art) = *guard {
        return (
            [
                (header::CONTENT_TYPE, art.mime),
                (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
            ],
            art.bytes.clone(),
        )
            .into_response();
    }
    StatusCode::NOT_FOUND.into_response()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AuthStatusResponse {
    pin_required: bool,
    authenticated: bool,
    is_localhost: bool,
}

async fn auth_status_handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Json<AuthStatusResponse> {
    let cfg = state.config.read().await;
    let pin_set = cfg
        .pin
        .as_deref()
        .map(str::trim)
        .map(|s| !s.is_empty())
        .unwrap_or(false);
    let local = is_loopback(&addr);
    drop(cfg);

    let token = extract_header_token(&headers);
    let authenticated = is_authorized(&state, &addr, token.as_deref()).await;

    Json(AuthStatusResponse {
        pin_required: pin_set && !local,
        authenticated,
        is_localhost: local,
    })
}

#[derive(Deserialize)]
struct AuthVerifyRequest {
    pin: String,
}

#[derive(Serialize)]
struct AuthVerifyResponse {
    ok: bool,
    token: Option<String>,
    error: Option<String>,
}

async fn auth_verify_handler(
    State(state): State<Arc<AppState>>,
    Json(body): Json<AuthVerifyRequest>,
) -> impl IntoResponse {
    let cfg = state.config.read().await;
    match cfg.pin.as_deref().map(str::trim).filter(|p| !p.is_empty()) {
        None => (
            StatusCode::OK,
            Json(AuthVerifyResponse {
                ok: true,
                token: Some(String::new()),
                error: None,
            }),
        ),
        Some(expected_pin) => {
            if constant_time_eq(body.pin.trim(), expected_pin) {
                let token = compute_session_token(expected_pin, &cfg.auth_secret);
                (
                    StatusCode::OK,
                    Json(AuthVerifyResponse {
                        ok: true,
                        token: Some(token),
                        error: None,
                    }),
                )
            } else {
                (
                    StatusCode::UNAUTHORIZED,
                    Json(AuthVerifyResponse {
                        ok: false,
                        token: None,
                        error: Some("Incorrect PIN".to_string()),
                    }),
                )
            }
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SetupInfoResponse {
    version: String,
    lan_ip: String,
    port: u16,
    deck_url: String,
    setup_url: String,
    qr_svg: String,
    config_dir: String,
    autostart: bool,
    pin_enabled: bool,
    connected_clients: usize,
    discord_config: DiscordConfigView,
    discord_state: DiscordState,
    ai_providers: Vec<AiProviderView>,
    weather_config: WeatherConfig,
    favorite_audio_devices: Vec<String>,
    audio_devices: Vec<AudioDeviceInfo>,
    audio_sessions: Vec<AudioSessionInfo>,
    custom_variables: HashMap<String, String>,
    custom_icons: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DiscordConfigView {
    client_id: String,
    has_client_secret: bool,
    redirect_uri: String,
    has_tokens: bool,
    fallback_mute_keys: Vec<String>,
    fallback_deafen_keys: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AiProviderView {
    id: String,
    name: String,
    kind: String,
    enabled: bool,
    has_api_key: bool,
    endpoint_url: Option<String>,
    json_path_used: Option<String>,
    json_path_limit: Option<String>,
    json_path_status: Option<String>,
    json_path_resets_at: Option<String>,
    local_path: Option<String>,
    command: Option<String>,
    process_names: Vec<String>,
    budget_limit: Option<f64>,
    unit: Option<String>,
    poll_interval_seconds: u32,
}

async fn setup_info_handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Result<Json<SetupInfoResponse>, StatusCode> {
    let token = extract_header_token(&headers);
    if !is_authorized(&state, &addr, token.as_deref()).await {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let _ = state.audio_cmd_tx.send(AudioCommand::RefreshAll);

    let cfg = state.config.read().await.clone();
    let discord_state = state.discord.read().await.clone();
    let audio_devices = state.audio_devices.read().await.clone();
    let audio_sessions = state.audio_sessions.read().await.clone();
    let lan_ip = detect_lan_ip();
    let deck_url = format!("http://{}:{}", lan_ip, cfg.port);
    let setup_url = format!("http://127.0.0.1:{}/setup", cfg.port);
    let qr_svg = generate_qr_svg(&deck_url);

    let ai_providers = cfg
        .ai_providers
        .into_iter()
        .map(|p| AiProviderView {
            id: p.id,
            name: p.name,
            kind: p.kind,
            enabled: p.enabled,
            has_api_key: !p.api_key.trim().is_empty(),
            endpoint_url: p.endpoint_url,
            json_path_used: p.json_path_used,
            json_path_limit: p.json_path_limit,
            json_path_status: p.json_path_status,
            json_path_resets_at: p.json_path_resets_at,
            local_path: p.local_path,
            command: p.command,
            process_names: p.process_names,
            budget_limit: p.budget_limit,
            unit: p.unit,
            poll_interval_seconds: p.poll_interval_seconds,
        })
        .collect();

    Ok(Json(SetupInfoResponse {
        version: env!("CARGO_PKG_VERSION").to_string(),
        lan_ip,
        port: cfg.port,
        deck_url,
        setup_url,
        qr_svg,
        config_dir: config_dir().display().to_string(),
        autostart: is_autostart_enabled(),
        pin_enabled: cfg
            .pin
            .as_deref()
            .map(str::trim)
            .map(|p| !p.is_empty())
            .unwrap_or(false),
        connected_clients: state.client_count(),
        discord_config: DiscordConfigView {
            client_id: cfg.discord.client_id,
            has_client_secret: !cfg.discord.client_secret.trim().is_empty(),
            redirect_uri: cfg.discord.redirect_uri,
            has_tokens: cfg.discord.access_token.is_some(),
            fallback_mute_keys: cfg.discord.fallback_mute_keys,
            fallback_deafen_keys: cfg.discord.fallback_deafen_keys,
        },
        discord_state,
        ai_providers,
        weather_config: cfg.weather,
        favorite_audio_devices: cfg.favorite_audio_devices,
        audio_devices,
        audio_sessions,
        custom_variables: cfg.custom_variables,
        custom_icons: list_custom_icon_names(),
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AiProviderUpdate {
    id: String,
    name: String,
    kind: String,
    #[serde(default = "default_true_val")]
    enabled: bool,
    #[serde(default)]
    api_key: Option<String>,
    #[serde(default)]
    clear_api_key: Option<bool>,
    #[serde(default)]
    endpoint_url: Option<String>,
    #[serde(default)]
    json_path_used: Option<String>,
    #[serde(default)]
    json_path_limit: Option<String>,
    #[serde(default)]
    json_path_status: Option<String>,
    #[serde(default)]
    json_path_resets_at: Option<String>,
    #[serde(default)]
    local_path: Option<String>,
    #[serde(default)]
    command: Option<String>,
    #[serde(default)]
    process_names: Vec<String>,
    #[serde(default)]
    budget_limit: Option<f64>,
    #[serde(default)]
    unit: Option<String>,
    #[serde(default = "default_ai_poll")]
    poll_interval_seconds: u32,
}

fn default_true_val() -> bool {
    true
}
fn default_ai_poll() -> u32 {
    20
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SetupUpdateConfigRequest {
    port: Option<u16>,
    pin: Option<String>,
    clear_pin: Option<bool>,
    autostart: Option<bool>,
    discord_client_id: Option<String>,
    discord_client_secret: Option<String>,
    discord_redirect_uri: Option<String>,
    fallback_mute_keys: Option<Vec<String>>,
    fallback_deafen_keys: Option<Vec<String>>,
    ai_providers: Option<Vec<AiProviderUpdate>>,
    weather: Option<WeatherConfig>,
    favorite_audio_devices: Option<Vec<String>>,
}

async fn setup_update_config_handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(req): Json<SetupUpdateConfigRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let token = extract_header_token(&headers);
    if !is_authorized(&state, &addr, token.as_deref()).await {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "Unauthorized" })),
        ));
    }

    let mut restart_needed = false;
    let mut discord_changed = false;
    let mut ai_changed = false;
    let mut weather_changed = false;

    {
        let mut cfg = state.config.write().await;

        if let Some(new_port) = req.port {
            if new_port < 1024 {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({ "error": "Port must be between 1024 and 65535" })),
                ));
            }
            if new_port != cfg.port {
                cfg.port = new_port;
                restart_needed = true;
            }
        }

        if req.clear_pin.unwrap_or(false) {
            cfg.pin = None;
        } else if let Some(pin) = req.pin {
            let trimmed = pin.trim().to_string();
            if trimmed.is_empty() {
                cfg.pin = None;
            } else if trimmed.len() < 4
                || trimmed.len() > 6
                || !trimmed.chars().all(|c| c.is_ascii_digit())
            {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({ "error": "PIN must be 4 to 6 digits" })),
                ));
            } else {
                cfg.pin = Some(trimmed);
            }
        }

        if let Some(cid) = req.discord_client_id {
            let trimmed = cid.trim().to_string();
            if trimmed != cfg.discord.client_id {
                cfg.discord.client_id = trimmed;
                cfg.discord.access_token = None;
                cfg.discord.refresh_token = None;
                discord_changed = true;
            }
        }

        if let Some(secret) = req.discord_client_secret {
            let trimmed = secret.trim().to_string();
            if !trimmed.is_empty() && trimmed != cfg.discord.client_secret {
                cfg.discord.client_secret = trimmed;
                discord_changed = true;
            }
        }

        if let Some(uri) = req.discord_redirect_uri {
            let trimmed = uri.trim().to_string();
            if !trimmed.is_empty() {
                cfg.discord.redirect_uri = trimmed;
                discord_changed = true;
            }
        }

        if let Some(keys) = req.fallback_mute_keys {
            cfg.discord.fallback_mute_keys = keys;
        }
        if let Some(keys) = req.fallback_deafen_keys {
            cfg.discord.fallback_deafen_keys = keys;
        }

        if let Some(incoming_ai) = req.ai_providers {
            let existing_keys: HashMap<String, (String, HashMap<String, String>)> = cfg
                .ai_providers
                .iter()
                .map(|p| (p.id.clone(), (p.api_key.clone(), p.headers.clone())))
                .collect();

            cfg.ai_providers = incoming_ai
                .into_iter()
                .map(|u| {
                    let (prev_key, prev_headers) =
                        existing_keys.get(&u.id).cloned().unwrap_or_default();
                    let api_key = if u.clear_api_key.unwrap_or(false) {
                        String::new()
                    } else if let Some(k) = u.api_key.filter(|s| !s.trim().is_empty()) {
                        k.trim().to_string()
                    } else {
                        prev_key
                    };
                    AiProviderConfig {
                        id: u.id,
                        name: u.name,
                        kind: u.kind,
                        enabled: u.enabled,
                        api_key,
                        endpoint_url: u.endpoint_url,
                        headers: prev_headers,
                        json_path_used: u.json_path_used,
                        json_path_limit: u.json_path_limit,
                        json_path_status: u.json_path_status,
                        json_path_resets_at: u.json_path_resets_at,
                        local_path: u.local_path,
                        command: u.command,
                        process_names: u.process_names,
                        budget_limit: u.budget_limit,
                        unit: u.unit,
                        poll_interval_seconds: u.poll_interval_seconds.max(5),
                    }
                })
                .collect();
            ai_changed = true;
        }

        if let Some(weather) = req.weather {
            cfg.weather = weather;
            weather_changed = true;
        }

        if let Some(fav_devs) = req.favorite_audio_devices {
            cfg.favorite_audio_devices = fav_devs;
        }

        save_config(&cfg).map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": format!("Failed to save config: {}", e) })),
            )
        })?;
    }

    if let Some(enabled) = req.autostart {
        if let Err(e) = set_autostart_enabled(enabled) {
            warn!("Failed to update autostart setting: {}", e);
        }
    }

    if discord_changed {
        let _ = state.discord_cmd_tx.send(DiscordCommand::Reconnect);
    }
    if ai_changed {
        state.ai_refresh_notify.notify_waiters();
    }
    if weather_changed {
        state.weather_refresh_notify.notify_waiters();
    }

    Ok(Json(serde_json::json!({
        "ok": true,
        "restartNeeded": restart_needed,
    })))
}

async fn discord_authorize_handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let token = extract_header_token(&headers);
    if !is_authorized(&state, &addr, token.as_deref()).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let _ = state.discord_cmd_tx.send(DiscordCommand::ForceAuthorize);
    Ok(Json(serde_json::json!({ "ok": true })))
}

async fn discord_disconnect_handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let token = extract_header_token(&headers);
    if !is_authorized(&state, &addr, token.as_deref()).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    {
        let mut cfg = state.config.write().await;
        cfg.discord.access_token = None;
        cfg.discord.refresh_token = None;
        let _ = save_config(&cfg);
    }
    let _ = state.discord_cmd_tx.send(DiscordCommand::Reconnect);
    Ok(Json(serde_json::json!({ "ok": true })))
}

#[derive(Deserialize)]
struct OAuthCallbackQuery {
    code: Option<String>,
    error: Option<String>,
}

async fn discord_callback_handler(Query(q): Query<OAuthCallbackQuery>) -> Html<String> {
    let msg = if let Some(err) = q.error {
        format!("Discord authorization declined: {}", err)
    } else if q.code.is_some() {
        "Discord authorization completed. You may close this window and return to DeckDaemon Studio."
            .to_string()
    } else {
        "DeckDaemon OAuth callback endpoint is active.".to_string()
    };
    Html(format!(
        "<!doctype html><html><body style='background:#09090b;color:#f4f4f5;font-family:Inter,system-ui,sans-serif;display:grid;place-items:center;height:100vh;margin:0'><div style='background:#111114;border:1px solid #222227;border-radius:10px;padding:24px 28px;max-width:420px'><h2 style='margin:0 0 8px;font-size:16px;font-weight:500'>DeckDaemon</h2><p style='margin:0;color:#a1a1aa;font-size:14px;line-height:1.5'>{}</p></div></body></html>",
        msg
    ))
}

async fn get_layout_handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Result<Json<DeckLayout>, StatusCode> {
    let token = extract_header_token(&headers);
    if !is_authorized(&state, &addr, token.as_deref()).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    Ok(Json(state.layout.read().await.clone()))
}

async fn put_layout_handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(mut layout): Json<DeckLayout>,
) -> Result<Json<DeckLayout>, (StatusCode, Json<serde_json::Value>)> {
    let token = extract_header_token(&headers);
    if !is_authorized(&state, &addr, token.as_deref()).await {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "Unauthorized" })),
        ));
    }

    if layout.profiles.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Layout must contain at least one profile" })),
        ));
    }

    layout.version = LAYOUT_SCHEMA_VERSION;
    for profile in &mut layout.profiles {
        profile.columns = profile.columns.clamp(2, 8);
        profile.rows = profile.rows.clamp(2, 6);
        if profile.pages.is_empty() {
            profile.pages.push(crate::config::DeckPage {
                id: format!("page-{}", uuid::Uuid::new_v4().simple()),
                name: "Main".to_string(),
                tiles: Vec::new(),
            });
        }
    }
    if !layout.profiles.iter().any(|p| p.id == layout.active_profile_id) {
        layout.active_profile_id = layout.profiles[0].id.clone();
    }

    save_layout(&layout).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": format!("Failed to save layout: {}", e) })),
        )
    })?;

    *state.layout.write().await = layout.clone();
    {
        let mut active = state.active_profile_id.write().await;
        if !layout.profiles.iter().any(|p| p.id == *active) {
            *active = layout.active_profile_id.clone();
        }
    }
    state.broadcast(ServerMessage::LayoutUpdate(layout.clone()));
    info!("v3 Layout saved and broadcast to connected decks");
    Ok(Json(layout))
}

async fn reset_layout_handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Result<Json<DeckLayout>, StatusCode> {
    let token = extract_header_token(&headers);
    if !is_authorized(&state, &addr, token.as_deref()).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let layout = default_layout();
    let _ = save_layout(&layout);
    *state.active_profile_id.write().await = layout.active_profile_id.clone();
    *state.layout.write().await = layout.clone();
    state.broadcast(ServerMessage::LayoutUpdate(layout.clone()));
    Ok(Json(layout))
}

// ============================================================================
// AUDIO SESSIONS, DEVICES, NATIVE FILE PICKER, WEATHER, ICONS, VARIABLES, BACKUP
// ============================================================================

async fn audio_sessions_handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Result<Json<Vec<AudioSessionInfo>>, StatusCode> {
    let token = extract_header_token(&headers);
    if !is_authorized(&state, &addr, token.as_deref()).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let _ = state.audio_cmd_tx.send(AudioCommand::RefreshAll);
    tokio::time::sleep(Duration::from_millis(60)).await;
    Ok(Json(state.audio_sessions.read().await.clone()))
}

async fn audio_devices_handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Result<Json<Vec<AudioDeviceInfo>>, StatusCode> {
    let token = extract_header_token(&headers);
    if !is_authorized(&state, &addr, token.as_deref()).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let _ = state.audio_cmd_tx.send(AudioCommand::RefreshAll);
    tokio::time::sleep(Duration::from_millis(60)).await;
    Ok(Json(state.audio_devices.read().await.clone()))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SwitchDeviceRequest {
    device_id: Option<String>,
    #[serde(default)]
    cycle: bool,
}

async fn audio_switch_device_handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(req): Json<SwitchDeviceRequest>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let token = extract_header_token(&headers);
    if !is_authorized(&state, &addr, token.as_deref()).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let _ = state.audio_cmd_tx.send(AudioCommand::SwitchDevice {
        device_id: req.device_id,
        cycle: req.cycle,
    });
    Ok(Json(serde_json::json!({ "ok": true })))
}

async fn pick_file_handler(ConnectInfo(addr): ConnectInfo<SocketAddr>) -> Result<Json<serde_json::Value>, StatusCode> {
    if !is_loopback(&addr) {
        return Err(StatusCode::FORBIDDEN);
    }
    let picked = rfd::AsyncFileDialog::new()
        .set_title("Select executable, script, or file")
        .pick_file()
        .await
        .map(|h| h.path().display().to_string());
    Ok(Json(serde_json::json!({ "path": picked })))
}

async fn pick_folder_handler(ConnectInfo(addr): ConnectInfo<SocketAddr>) -> Result<Json<serde_json::Value>, StatusCode> {
    if !is_loopback(&addr) {
        return Err(StatusCode::FORBIDDEN);
    }
    let picked = rfd::AsyncFileDialog::new()
        .set_title("Select workspace directory")
        .pick_folder()
        .await
        .map(|h| h.path().display().to_string());
    Ok(Json(serde_json::json!({ "path": picked })))
}

#[derive(Deserialize)]
struct WeatherSearchQuery {
    q: String,
}

async fn weather_search_handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(query): Query<WeatherSearchQuery>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let token = extract_header_token(&headers);
    if !is_authorized(&state, &addr, token.as_deref()).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    match search_locations(&state.http_client, &query.q).await {
        Ok(items) => Ok(Json(serde_json::json!({ "results": items }))),
        Err(e) => Ok(Json(serde_json::json!({ "results": [], "error": e }))),
    }
}

async fn ai_refresh_handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let token = extract_header_token(&headers);
    if !is_authorized(&state, &addr, token.as_deref()).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    state.ai_refresh_notify.notify_waiters();
    Ok(Json(serde_json::json!({ "ok": true })))
}

fn sanitize_icon_name(raw: &str) -> Option<String> {
    let base = std::path::Path::new(raw)
        .file_name()?
        .to_string_lossy()
        .to_string();
    let lower = base.to_ascii_lowercase();
    if !(lower.ends_with(".svg") || lower.ends_with(".png") || lower.ends_with(".webp")) {
        return None;
    }
    let clean: String = base
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_' || *c == '.')
        .collect();
    if clean.len() < 5 || clean.starts_with('.') {
        return None;
    }
    Some(clean)
}

fn list_custom_icon_names() -> Vec<String> {
    let mut names = Vec::new();
    if let Ok(entries) = fs::read_dir(icons_dir()) {
        for entry in entries.flatten() {
            if let Some(name) = entry.file_name().to_str() {
                if sanitize_icon_name(name).is_some() {
                    names.push(name.to_string());
                }
            }
        }
    }
    names.sort();
    names
}

async fn list_icons_handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Result<Json<Vec<String>>, StatusCode> {
    let token = extract_header_token(&headers);
    if !is_authorized(&state, &addr, token.as_deref()).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    Ok(Json(list_custom_icon_names()))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UploadIconRequest {
    name: String,
    data_base64: String,
}

async fn upload_icon_handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(req): Json<UploadIconRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let token = extract_header_token(&headers);
    if !is_authorized(&state, &addr, token.as_deref()).await {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "Unauthorized" })),
        ));
    }
    let Some(clean_name) = sanitize_icon_name(&req.name) else {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Icon filename must end with .svg, .png, or .webp" })),
        ));
    };

    let b64 = req
        .data_base64
        .split(',')
        .last()
        .unwrap_or(&req.data_base64)
        .trim();
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(b64)
        .map_err(|_| {
            (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": "Invalid base64 image payload" })),
            )
        })?;

    if bytes.is_empty() || bytes.len() > 512 * 1024 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Icon size must be under 512 KB" })),
        ));
    }

    let dest = icons_dir().join(&clean_name);
    fs::write(&dest, &bytes).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
    })?;

    Ok(Json(serde_json::json!({
        "ok": true,
        "name": clean_name,
        "icons": list_custom_icon_names(),
    })))
}

async fn get_icon_handler(AxumPath(name): AxumPath<String>) -> Response {
    let Some(clean_name) = sanitize_icon_name(&name) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let path = icons_dir().join(&clean_name);
    match fs::read(&path) {
        Ok(bytes) => {
            let mime = mime_guess::from_path(&path).first_or_octet_stream();
            (
                [
                    (header::CONTENT_TYPE, mime.as_ref().to_string()),
                    (header::CACHE_CONTROL, "public, max-age=86400".to_string()),
                ],
                bytes,
            )
                .into_response()
        }
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn delete_icon_handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    AxumPath(name): AxumPath<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let token = extract_header_token(&headers);
    if !is_authorized(&state, &addr, token.as_deref()).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let Some(clean_name) = sanitize_icon_name(&name) else {
        return Err(StatusCode::BAD_REQUEST);
    };
    let _ = fs::remove_file(icons_dir().join(&clean_name));
    Ok(Json(serde_json::json!({
        "ok": true,
        "icons": list_custom_icon_names(),
    })))
}

#[derive(Deserialize)]
struct VariableValueBody {
    value: String,
}

async fn set_variable_handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    AxumPath(name): AxumPath<String>,
    Json(body): Json<VariableValueBody>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let token = extract_header_token(&headers);
    if !is_authorized(&state, &addr, token.as_deref()).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let key = name.trim().to_string();
    if key.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    {
        let mut cfg = state.config.write().await;
        cfg.custom_variables.insert(key.clone(), body.value.clone());
        let _ = save_config(&cfg);
    }
    state.set_variables_batch(vec![(key, body.value)]).await;
    Ok(Json(serde_json::json!({ "ok": true })))
}

async fn delete_variable_handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    AxumPath(name): AxumPath<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let token = extract_header_token(&headers);
    if !is_authorized(&state, &addr, token.as_deref()).await {
        return Err(StatusCode::UNAUTHORIZED);
    }
    {
        let mut cfg = state.config.write().await;
        cfg.custom_variables.remove(&name);
        let _ = save_config(&cfg);
    }
    {
        let mut vars = state.variables.write().await;
        vars.remove(&name);
        let snap = vars.clone();
        drop(vars);
        state.broadcast(ServerMessage::VariablesUpdate(snap));
    }
    Ok(Json(serde_json::json!({ "ok": true })))
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BackupBundle {
    format: String,
    version: u32,
    exported_at: String,
    layout: DeckLayout,
    #[serde(default)]
    weather: Option<WeatherConfig>,
    #[serde(default)]
    favorite_audio_devices: Vec<String>,
    #[serde(default)]
    custom_variables: HashMap<String, String>,
    #[serde(default)]
    custom_icons: HashMap<String, String>,
}

async fn backup_export_handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Result<Json<BackupBundle>, StatusCode> {
    let token = extract_header_token(&headers);
    if !is_authorized(&state, &addr, token.as_deref()).await {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let layout = state.layout.read().await.clone();
    let cfg = state.config.read().await.clone();

    let mut custom_icons = HashMap::new();
    for icon_name in list_custom_icon_names() {
        if let Ok(bytes) = fs::read(icons_dir().join(&icon_name)) {
            custom_icons.insert(
                icon_name,
                base64::engine::general_purpose::STANDARD.encode(bytes),
            );
        }
    }

    Ok(Json(BackupBundle {
        format: "deckdaemon-backup".to_string(),
        version: LAYOUT_SCHEMA_VERSION,
        exported_at: Utc::now().to_rfc3339(),
        layout,
        weather: Some(cfg.weather),
        favorite_audio_devices: cfg.favorite_audio_devices,
        custom_variables: cfg.custom_variables,
        custom_icons,
    }))
}

async fn backup_import_handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(raw): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let token = extract_header_token(&headers);
    if !is_authorized(&state, &addr, token.as_deref()).await {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "Unauthorized" })),
        ));
    }

    // Accept either a full BackupBundle OR a raw DeckLayout JSON file
    let (layout, weather, fav_devs, custom_vars, icons) =
        if let Ok(bundle) = serde_json::from_value::<BackupBundle>(raw.clone()) {
            (
                bundle.layout,
                bundle.weather,
                Some(bundle.favorite_audio_devices),
                Some(bundle.custom_variables),
                Some(bundle.custom_icons),
            )
        } else if let Ok(layout_only) = serde_json::from_value::<DeckLayout>(raw) {
            (layout_only, None, None, None, None)
        } else {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": "Unrecognized backup or layout JSON format" })),
            ));
        };

    if layout.profiles.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Backup contains no profiles" })),
        ));
    }

    let _ = save_layout(&layout);
    *state.layout.write().await = layout.clone();
    *state.active_profile_id.write().await = layout.active_profile_id.clone();

    if weather.is_some() || fav_devs.is_some() || custom_vars.is_some() {
        let mut cfg = state.config.write().await;
        if let Some(w) = weather {
            cfg.weather = w;
        }
        if let Some(devs) = fav_devs {
            cfg.favorite_audio_devices = devs;
        }
        if let Some(vars) = custom_vars {
            cfg.custom_variables = vars.clone();
            drop(cfg);
            let pairs: Vec<(String, String)> = vars.into_iter().collect();
            state.set_variables_batch(pairs).await;
        } else {
            let _ = save_config(&cfg);
        }
        let cfg_r = state.config.read().await;
        let _ = save_config(&cfg_r);
        state.weather_refresh_notify.notify_waiters();
    }

    if let Some(icon_map) = icons {
        for (name, b64) in icon_map {
            if let Some(clean) = sanitize_icon_name(&name) {
                if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(b64.trim()) {
                    if bytes.len() <= 512 * 1024 {
                        let _ = fs::write(icons_dir().join(clean), bytes);
                    }
                }
            }
        }
    }

    state.broadcast(ServerMessage::LayoutUpdate(layout));
    Ok(Json(serde_json::json!({ "ok": true })))
}

// ============================================================================
// HTTP POLL PROXY
// ============================================================================

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HttpPollRequest {
    url: String,
    #[serde(default = "default_get")]
    method: String,
    #[serde(default)]
    headers: HashMap<String, String>,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    json_path: Option<String>,
}

fn default_get() -> String {
    "GET".to_string()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HttpPollResponse {
    ok: bool,
    status_code: Option<u16>,
    value: Option<String>,
    error: Option<String>,
}

async fn http_poll_handler(
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(req): Json<HttpPollRequest>,
) -> Result<Json<HttpPollResponse>, StatusCode> {
    let token = extract_header_token(&headers);
    if !is_authorized(&state, &addr, token.as_deref()).await {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let method =
        Method::from_bytes(req.method.trim().to_uppercase().as_bytes()).unwrap_or(Method::GET);

    let mut builder = state.http_client.request(method, &req.url);
    for (k, v) in &req.headers {
        if let (Ok(name), Ok(val)) = (
            HeaderName::from_bytes(k.as_bytes()),
            HeaderValue::from_str(v),
        ) {
            builder = builder.header(name, val);
        }
    }
    if let Some(body) = req.body {
        if !body.is_empty() {
            builder = builder.body(body);
        }
    }

    match builder.send().await {
        Ok(resp) => {
            let status = resp.status().as_u16();
            let ok = resp.status().is_success();
            let text = resp.text().await.unwrap_or_default();
            let extracted = if let Some(path) = req.json_path.as_deref().filter(|p| !p.trim().is_empty()) {
                match serde_json::from_str::<serde_json::Value>(&text) {
                    Ok(json) => extract_json_path(&json, path),
                    Err(_) => Some(truncate_text(&text, 32)),
                }
            } else {
                Some(truncate_text(&text, 32))
            };
            Ok(Json(HttpPollResponse {
                ok,
                status_code: Some(status),
                value: extracted,
                error: if ok { None } else { Some(format!("HTTP {}", status)) },
            }))
        }
        Err(e) => Ok(Json(HttpPollResponse {
            ok: false,
            status_code: None,
            value: None,
            error: Some(e.to_string()),
        })),
    }
}

fn extract_json_path(val: &serde_json::Value, path: &str) -> Option<String> {
    let mut current = val;
    for segment in path.split('.').map(str::trim).filter(|s| !s.is_empty()) {
        if let Ok(idx) = segment.parse::<usize>() {
            current = current.get(idx)?;
        } else {
            current = current.get(segment)?;
        }
    }
    match current {
        serde_json::Value::String(s) => Some(s.clone()),
        serde_json::Value::Number(n) => Some(n.to_string()),
        serde_json::Value::Bool(b) => Some(if *b { "true" } else { "false" }.to_string()),
        serde_json::Value::Null => Some("—".to_string()),
        other => Some(truncate_text(&other.to_string(), 32)),
    }
}

fn truncate_text(s: &str, max_chars: usize) -> String {
    let trimmed = s.trim();
    if trimmed.chars().count() <= max_chars {
        trimmed.to_string()
    } else {
        let mut out: String = trimmed.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

// ============================================================================
// WEBSOCKET REAL-TIME ENGINE
// ============================================================================

#[derive(Deserialize)]
struct WsQuery {
    token: Option<String>,
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(query): Query<WsQuery>,
) -> Response {
    let token = query.token.or_else(|| extract_header_token(&headers));
    if !is_authorized(&state, &addr, token.as_deref()).await {
        return StatusCode::UNAUTHORIZED.into_response();
    }

    ws.on_upgrade(move |socket| handle_ws_socket(socket, state, addr))
}

async fn handle_ws_socket(socket: WebSocket, state: Arc<AppState>, addr: SocketAddr) {
    let count = state.increment_clients();
    info!("Deck client connected from {} (active: {})", addr, count);

    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.tx.subscribe();

    let initial = ServerMessage::FullState(state.full_state().await);
    if let Ok(json) = serde_json::to_string(&initial) {
        if sender.send(Message::Text(json.into())).await.is_err() {
            state.decrement_clients();
            return;
        }
    }

    let send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if let Ok(json) = serde_json::to_string(&msg) {
                if sender.send(Message::Text(json.into())).await.is_err() {
                    break;
                }
            }
        }
    });

    let state_for_recv = state.clone();
    let recv_task = tokio::spawn(async move {
        while let Some(Ok(frame)) = receiver.next().await {
            match frame {
                Message::Text(text) => match serde_json::from_str::<ClientMessage>(&text) {
                    Ok(ClientMessage::Action(action)) => {
                        dispatch_action(state_for_recv.clone(), action).await;
                    }
                    Ok(ClientMessage::SetProfilePin { pinned }) => {
                        state_for_recv.set_profile_pinned(pinned);
                        let pid = state_for_recv.active_profile_id.read().await.clone();
                        let pname = state_for_recv
                            .layout
                            .read()
                            .await
                            .profiles
                            .iter()
                            .find(|p| p.id == pid)
                            .map(|p| p.name.clone())
                            .unwrap_or_default();
                        state_for_recv.broadcast(ServerMessage::ProfileSwitch(
                            ProfileSwitchPayload {
                                profile_id: pid,
                                profile_name: pname,
                                automatic: false,
                                process_name: None,
                                pinned,
                            },
                        ));
                        state_for_recv.toast(
                            "info",
                            if pinned {
                                "Auto-switch paused"
                            } else {
                                "Auto-switch active"
                            },
                            None,
                        );
                    }
                    Ok(ClientMessage::SwitchProfile { profile_id }) => {
                        state_for_recv.switch_profile(&profile_id, false, None).await;
                    }
                    Ok(ClientMessage::Ping) => {}
                    Err(e) => {
                        debug!("Ignoring invalid WS payload: {}", e);
                    }
                },
                Message::Close(_) => break,
                _ => {}
            }
        }
    });

    tokio::select! {
        _ = send_task => {},
        _ = recv_task => {},
    }

    let remaining = state.decrement_clients();
    info!("Deck client disconnected from {} (active: {})", addr, remaining);
}

fn dispatch_action(state: Arc<AppState>, action: ClientAction) -> Pin<Box<dyn Future<Output = ()> + Send>> {
    Box::pin(async move {
        match action {
            ClientAction::DiscordToggleMute => {
                let discord_state = state.discord.read().await.clone();
                if discord_state.connected && discord_state.authenticated {
                    let _ = state.discord_cmd_tx.send(DiscordCommand::ToggleMute);
                } else {
                    let keys = state.config.read().await.discord.fallback_mute_keys.clone();
                    if !keys.is_empty() {
                        tokio::task::spawn_blocking(move || {
                            if let Err(e) = send_hotkey(&keys) {
                                warn!("Fallback Discord mute hotkey failed: {}", e);
                            }
                        });
                    }
                }
            }
            ClientAction::DiscordToggleDeafen => {
                let discord_state = state.discord.read().await.clone();
                if discord_state.connected && discord_state.authenticated {
                    let _ = state.discord_cmd_tx.send(DiscordCommand::ToggleDeafen);
                } else {
                    let keys = state.config.read().await.discord.fallback_deafen_keys.clone();
                    if !keys.is_empty() {
                        tokio::task::spawn_blocking(move || {
                            if let Err(e) = send_hotkey(&keys) {
                                warn!("Fallback Discord deafen hotkey failed: {}", e);
                            }
                        });
                    }
                }
            }
            ClientAction::MediaPlayPause => {
                let _ = state.media_cmd_tx.send(MediaCommand::PlayPause);
            }
            ClientAction::MediaNext => {
                let _ = state.media_cmd_tx.send(MediaCommand::Next);
            }
            ClientAction::MediaPrevious => {
                let _ = state.media_cmd_tx.send(MediaCommand::Previous);
            }
            ClientAction::AudioSetVolume { value } => {
                let _ = state.audio_cmd_tx.send(AudioCommand::SetVolume(value.min(100)));
            }
            ClientAction::AudioToggleMute => {
                let _ = state.audio_cmd_tx.send(AudioCommand::ToggleMute);
            }
            ClientAction::AudioSetAppVolume {
                process_name,
                value,
            } => {
                let _ = state.audio_cmd_tx.send(AudioCommand::SetAppVolume {
                    process_name,
                    value: value.min(100),
                });
            }
            ClientAction::AudioToggleAppMute { process_name } => {
                let _ = state
                    .audio_cmd_tx
                    .send(AudioCommand::ToggleAppMute { process_name });
            }
            ClientAction::AudioSetFocusedVolume { value } => {
                let _ = state
                    .audio_cmd_tx
                    .send(AudioCommand::SetFocusedVolume(value.min(100)));
            }
            ClientAction::AudioToggleFocusedMute => {
                let _ = state.audio_cmd_tx.send(AudioCommand::ToggleFocusedMute);
            }
            ClientAction::AudioSwitchDevice { device_id, cycle } => {
                let _ = state
                    .audio_cmd_tx
                    .send(AudioCommand::SwitchDevice { device_id, cycle });
            }
            ClientAction::Hotkey { keys } => {
                tokio::task::spawn_blocking(move || {
                    if let Err(e) = send_hotkey(&keys) {
                        warn!("Hotkey injection failed for {:?}: {}", keys, e);
                    }
                });
            }
            ClientAction::Launch { path, args } => {
                let st = state.clone();
                tokio::spawn(async move {
                    if let Err(e) = launch_target(&path, &args).await {
                        warn!("Failed to launch '{}': {}", path, e);
                        st.toast("error", "Launch failed", Some(e));
                    }
                });
            }
            ClientAction::OpenUrl { url } => {
                let st = state.clone();
                tokio::spawn(async move {
                    let target = url.clone();
                    let res = tokio::task::spawn_blocking(move || shell_open(&target, None)).await;
                    if let Ok(Err(e)) = res {
                        st.toast("error", "Failed to open URL", Some(e));
                    }
                });
            }
            ClientAction::OpenWorkspace { path, ide } => {
                let st = state.clone();
                tokio::spawn(async move {
                    match open_workspace(&path, &ide).await {
                        Ok(()) => st.toast("success", format!("Opened in {}", ide), Some(path)),
                        Err(e) => st.toast("error", "Workspace launch failed", Some(e)),
                    }
                });
            }
            ClientAction::AiPrompt {
                text,
                auto_submit,
                restore_clipboard,
            } => {
                let st = state.clone();
                tokio::task::spawn_blocking(move || {
                    match inject_ai_prompt(&text, auto_submit, restore_clipboard) {
                        Ok(()) => st.toast(
                            "success",
                            if auto_submit {
                                "Prompt submitted"
                            } else {
                                "Prompt pasted"
                            },
                            None,
                        ),
                        Err(e) => st.toast("error", "Prompt inject failed", Some(e)),
                    }
                });
            }
            ClientAction::RunScript {
                shell,
                script,
                tile_id,
            } => {
                let st = state.clone();
                tokio::spawn(async move {
                    let (ok, output) = run_silent_script(&shell, &script).await;
                    st.toast(
                        if ok { "success" } else { "error" },
                        if ok { "Script completed" } else { "Script error" },
                        Some(output.clone()),
                    );
                    st.broadcast(ServerMessage::ActionResult(ActionResultPayload {
                        tile_id,
                        ok,
                        message: Some(output),
                        status_code: None,
                    }));
                });
            }
            ClientAction::SwitchProfile { profile_id } => {
                state.switch_profile(&profile_id, false, None).await;
            }
            ClientAction::SetVariable { name, value } => {
                let key = name.trim().to_string();
                if !key.is_empty() {
                    {
                        let mut cfg = state.config.write().await;
                        cfg.custom_variables.insert(key.clone(), value.clone());
                        let _ = save_config(&cfg);
                    }
                    state.set_variables_batch(vec![(key.clone(), value.clone())]).await;
                    state.toast("info", format!("{} = {}", key, value), None);
                }
            }
            ClientAction::MultiAction { steps, tile_id } => {
                let st = state.clone();
                tokio::spawn(async move {
                    execute_macro_steps(st, steps, tile_id).await;
                });
            }
            ClientAction::Webhook {
                url,
                method,
                headers,
                body,
                tile_id,
            } => {
                let state_clone = state.clone();
                tokio::spawn(async move {
                    let method = Method::from_bytes(method.trim().to_uppercase().as_bytes())
                        .unwrap_or(Method::POST);
                    let mut builder = state_clone.http_client.request(method, &url);
                    for (k, v) in &headers {
                        if let (Ok(name), Ok(val)) = (
                            HeaderName::from_bytes(k.as_bytes()),
                            HeaderValue::from_str(v),
                        ) {
                            builder = builder.header(name, val);
                        }
                    }
                    if let Some(b) = body {
                        if !b.is_empty() {
                            builder = builder.body(b);
                        }
                    }

                    let result = match builder.send().await {
                        Ok(resp) => {
                            let status = resp.status().as_u16();
                            let ok = resp.status().is_success();
                            ActionResultPayload {
                                tile_id,
                                ok,
                                message: Some(format!("HTTP {}", status)),
                                status_code: Some(status),
                            }
                        }
                        Err(e) => ActionResultPayload {
                            tile_id,
                            ok: false,
                            message: Some(e.to_string()),
                            status_code: None,
                        },
                    };
                    state_clone.broadcast(ServerMessage::ActionResult(result));
                });
            }
        }
    })
}

async fn execute_macro_steps(state: Arc<AppState>, steps: Vec<MacroStep>, tile_id: Option<String>) {
    let mut ran = 0usize;
    for step in steps {
        if step.enabled == Some(false) {
            continue;
        }
        if step.delay_ms > 0 {
            tokio::time::sleep(Duration::from_millis(step.delay_ms.min(30_000) as u64)).await;
        }
        if let Some(client_action) = tile_action_to_client_action(*step.action, tile_id.clone()) {
            dispatch_action(state.clone(), client_action).await;
            ran += 1;
        }
    }
    state.toast("success", format!("Sequence ran ({} steps)", ran), None);
}

fn tile_action_to_client_action(
    a: TileActionConfig,
    tile_id: Option<String>,
) -> Option<ClientAction> {
    Some(match a {
        TileActionConfig::DiscordToggleMute => ClientAction::DiscordToggleMute,
        TileActionConfig::DiscordToggleDeafen => ClientAction::DiscordToggleDeafen,
        TileActionConfig::AudioToggleMute => ClientAction::AudioToggleMute,
        TileActionConfig::AudioSwitchDevice { device_id, cycle } => {
            ClientAction::AudioSwitchDevice { device_id, cycle }
        }
        TileActionConfig::MediaPlayPause => ClientAction::MediaPlayPause,
        TileActionConfig::MediaNext => ClientAction::MediaNext,
        TileActionConfig::MediaPrevious => ClientAction::MediaPrevious,
        TileActionConfig::Hotkey { keys } => ClientAction::Hotkey { keys },
        TileActionConfig::Launch { path, args } => ClientAction::Launch { path, args },
        TileActionConfig::OpenUrl { url } => ClientAction::OpenUrl { url },
        TileActionConfig::OpenWorkspace { path, ide } => ClientAction::OpenWorkspace { path, ide },
        TileActionConfig::AiPrompt {
            text,
            auto_submit,
            restore_clipboard,
        } => ClientAction::AiPrompt {
            text,
            auto_submit,
            restore_clipboard,
        },
        TileActionConfig::RunScript { shell, script } => ClientAction::RunScript {
            shell,
            script,
            tile_id,
        },
        TileActionConfig::SwitchProfile { profile_id } => {
            ClientAction::SwitchProfile { profile_id }
        }
        TileActionConfig::SetVariable { name, value } => ClientAction::SetVariable { name, value },
        TileActionConfig::MultiAction { .. } => return None, // Guard against infinite nesting
        TileActionConfig::Webhook {
            url,
            method,
            headers,
            body,
        } => ClientAction::Webhook {
            url,
            method,
            headers,
            body,
            tile_id,
        },
    })
}

async fn static_asset_handler(uri: Uri) -> Response {
    let raw_path = uri.path().trim_start_matches('/');
    let path = if raw_path.is_empty() {
        "index.html"
    } else {
        raw_path
    };

    if let Some(content) = FrontendAssets::get(path) {
        let mime = mime_guess::from_path(path).first_or_octet_stream();
        return (
            [(header::CONTENT_TYPE, mime.as_ref().to_string())],
            content.data.into_owned(),
        )
            .into_response();
    }

    if !path.contains('.') {
        if let Some(index) = FrontendAssets::get("index.html") {
            return (
                [(header::CONTENT_TYPE, "text/html; charset=utf-8".to_string())],
                index.data.into_owned(),
            )
                .into_response();
        }
    }

    StatusCode::NOT_FOUND.into_response()
}
