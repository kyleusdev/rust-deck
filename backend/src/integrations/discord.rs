use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::windows::named_pipe::{ClientOptions, NamedPipeClient};
use tokio::sync::mpsc;
use tracing::{debug, info, warn};
use uuid::Uuid;

use crate::config::save_config;
use crate::protocol::DiscordState;
use crate::state::AppState;

const OP_HANDSHAKE: u32 = 0;
const OP_FRAME: u32 = 1;
const OP_CLOSE: u32 = 2;
const OP_PING: u32 = 3;
const OP_PONG: u32 = 4;

const MAX_FRAME_LEN: usize = 4 * 1024 * 1024;

#[derive(Debug, Clone)]
pub enum DiscordCommand {
    ToggleMute,
    ToggleDeafen,
    Reconnect,
    ForceAuthorize,
}

#[derive(Debug, Deserialize)]
struct OAuthTokenResponse {
    access_token: String,
    refresh_token: Option<String>,
}

pub fn spawn_discord_worker(
    state: Arc<AppState>,
    mut cmd_rx: mpsc::UnboundedReceiver<DiscordCommand>,
) {
    tokio::spawn(async move {
        let mut backoff_secs = 2u64;
        let mut force_authorize_next = false;

        loop {
            let cfg = state.config.read().await.discord.clone();

            if !cfg.is_configured() {
                state
                    .update_discord(DiscordState {
                        connected: false,
                        configured: false,
                        authenticated: false,
                        mute: false,
                        deaf: false,
                        status_message: Some(
                            "RPC not configured — using hotkey fallback".to_string(),
                        ),
                    })
                    .await;

                match cmd_rx.recv().await {
                    Some(DiscordCommand::ForceAuthorize) => {
                        force_authorize_next = true;
                        backoff_secs = 2;
                    }
                    Some(DiscordCommand::Reconnect) => {
                        backoff_secs = 2;
                    }
                    Some(_) => {}
                    None => break,
                }
                continue;
            }

            match connect_discord_pipe() {
                Some((pipe_path, mut pipe)) => {
                    info!("Connected to Discord IPC pipe: {}", pipe_path);
                    backoff_secs = 2;

                    let force_auth = force_authorize_next;
                    force_authorize_next = false;

                    match run_discord_session(&state, &mut pipe, &mut cmd_rx, force_auth).await {
                        SessionExit::Restart { force_authorize } => {
                            force_authorize_next = force_authorize;
                            backoff_secs = 1;
                        }
                        SessionExit::Disconnected(reason) => {
                            debug!("Discord IPC session ended: {}", reason);
                            state
                                .update_discord(DiscordState {
                                    connected: false,
                                    configured: true,
                                    authenticated: false,
                                    mute: false,
                                    deaf: false,
                                    status_message: Some(reason),
                                })
                                .await;
                        }
                        SessionExit::Shutdown => break,
                    }
                }
                None => {
                    state
                        .update_discord(DiscordState {
                            connected: false,
                            configured: true,
                            authenticated: false,
                            mute: false,
                            deaf: false,
                            status_message: Some("Discord desktop client not detected".to_string()),
                        })
                        .await;
                }
            }

            let sleep = tokio::time::sleep(Duration::from_secs(backoff_secs));
            tokio::pin!(sleep);
            backoff_secs = (backoff_secs * 2).min(15);

            tokio::select! {
                _ = &mut sleep => {},
                cmd = cmd_rx.recv() => {
                    match cmd {
                        Some(DiscordCommand::ForceAuthorize) => {
                            force_authorize_next = true;
                            backoff_secs = 2;
                        }
                        Some(DiscordCommand::Reconnect) => {
                            backoff_secs = 2;
                        }
                        Some(_) => {}
                        None => break,
                    }
                }
            }
        }
    });
}

enum SessionExit {
    Restart { force_authorize: bool },
    Disconnected(String),
    Shutdown,
}

fn connect_discord_pipe() -> Option<(String, NamedPipeClient)> {
    for i in 0..=9 {
        let path = format!(r"\\?\pipe\discord-ipc-{}", i);
        if let Ok(client) = ClientOptions::new().open(&path) {
            return Some((path, client));
        }
    }
    None
}

async fn write_frame(
    pipe: &mut NamedPipeClient,
    opcode: u32,
    payload: &Value,
) -> Result<(), String> {
    let bytes = serde_json::to_vec(payload).map_err(|e| e.to_string())?;
    let mut header = [0u8; 8];
    header[0..4].copy_from_slice(&opcode.to_le_bytes());
    header[4..8].copy_from_slice(&(bytes.len() as u32).to_le_bytes());

    pipe.write_all(&header)
        .await
        .map_err(|e| format!("IPC header write failed: {}", e))?;
    pipe.write_all(&bytes)
        .await
        .map_err(|e| format!("IPC payload write failed: {}", e))?;
    pipe.flush()
        .await
        .map_err(|e| format!("IPC flush failed: {}", e))?;
    Ok(())
}

async fn read_frame(pipe: &mut NamedPipeClient) -> Result<(u32, Value), String> {
    let mut header = [0u8; 8];
    pipe.read_exact(&mut header)
        .await
        .map_err(|e| format!("IPC read closed: {}", e))?;

    let opcode = u32::from_le_bytes([header[0], header[1], header[2], header[3]]);
    let length = u32::from_le_bytes([header[4], header[5], header[6], header[7]]) as usize;

    if length > MAX_FRAME_LEN {
        return Err(format!("IPC frame exceeds max length ({} bytes)", length));
    }

    let mut payload = vec![0u8; length];
    pipe.read_exact(&mut payload)
        .await
        .map_err(|e| format!("IPC payload read failed: {}", e))?;

    let val = serde_json::from_slice::<Value>(&payload)
        .map_err(|e| format!("IPC invalid JSON: {}", e))?;
    Ok((opcode, val))
}

async fn wait_for_nonce(
    pipe: &mut NamedPipeClient,
    expected_nonce: &str,
    timeout: Duration,
) -> Result<Value, String> {
    tokio::time::timeout(timeout, async {
        loop {
            let (op, val) = read_frame(pipe).await?;
            match op {
                OP_PING => {
                    let _ = write_frame(pipe, OP_PONG, &val).await;
                }
                OP_CLOSE => return Err("Discord closed IPC connection".to_string()),
                OP_FRAME => {
                    if val.get("nonce").and_then(Value::as_str) == Some(expected_nonce) {
                        return Ok(val);
                    }
                }
                _ => {}
            }
        }
    })
    .await
    .map_err(|_| "Timed out waiting for Discord RPC response".to_string())?
}

async fn run_discord_session(
    state: &Arc<AppState>,
    pipe: &mut NamedPipeClient,
    cmd_rx: &mut mpsc::UnboundedReceiver<DiscordCommand>,
    force_authorize: bool,
) -> SessionExit {
    let discord_cfg = state.config.read().await.discord.clone();

    if let Err(e) = write_frame(
        pipe,
        OP_HANDSHAKE,
        &json!({
            "v": 1,
            "client_id": discord_cfg.client_id,
        }),
    )
    .await
    {
        return SessionExit::Disconnected(e);
    }

    match tokio::time::timeout(Duration::from_secs(8), read_frame(pipe)).await {
        Ok(Ok((OP_FRAME, val))) => {
            if val.get("evt").and_then(Value::as_str) == Some("ERROR") {
                let msg = val
                    .pointer("/data/message")
                    .and_then(Value::as_str)
                    .unwrap_or("Discord rejected handshake (check Client ID)");
                return SessionExit::Disconnected(msg.to_string());
            }
        }
        Ok(Ok((OP_CLOSE, val))) => {
            let msg = val
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("Discord closed handshake");
            return SessionExit::Disconnected(msg.to_string());
        }
        Ok(Err(e)) => return SessionExit::Disconnected(e),
        Err(_) => return SessionExit::Disconnected("Discord handshake timed out".to_string()),
        _ => {}
    }

    state
        .update_discord(DiscordState {
            connected: true,
            configured: true,
            authenticated: false,
            mute: false,
            deaf: false,
            status_message: Some("Authenticating with Discord...".to_string()),
        })
        .await;

    if let Err(e) = authenticate_session(state, pipe, force_authorize).await {
        warn!("Discord RPC authentication failed: {}", e);
        return SessionExit::Disconnected(e);
    }

    let mut current_mute = false;
    let mut current_deaf = false;

    let get_nonce = Uuid::new_v4().to_string();
    if write_frame(
        pipe,
        OP_FRAME,
        &json!({
            "cmd": "GET_VOICE_SETTINGS",
            "args": {},
            "nonce": get_nonce,
        }),
    )
    .await
    .is_ok()
    {
        if let Ok(resp) = wait_for_nonce(pipe, &get_nonce, Duration::from_secs(5)).await {
            if let Some((m, d)) = extract_voice_flags(&resp) {
                current_mute = m;
                current_deaf = d;
            }
        }
    }

    let sub_nonce = Uuid::new_v4().to_string();
    if let Err(e) = write_frame(
        pipe,
        OP_FRAME,
        &json!({
            "cmd": "SUBSCRIBE",
            "evt": "VOICE_SETTINGS_UPDATE",
            "args": {},
            "nonce": sub_nonce,
        }),
    )
    .await
    {
        return SessionExit::Disconnected(e);
    }

    state
        .update_discord(DiscordState {
            connected: true,
            configured: true,
            authenticated: true,
            mute: current_mute,
            deaf: current_deaf,
            status_message: Some("Connected to Discord RPC".to_string()),
        })
        .await;

    loop {
        tokio::select! {
            frame_res = read_frame(pipe) => {
                match frame_res {
                    Ok((OP_PING, val)) => {
                        let _ = write_frame(pipe, OP_PONG, &val).await;
                    }
                    Ok((OP_CLOSE, _)) => {
                        return SessionExit::Disconnected("Discord closed connection".to_string());
                    }
                    Ok((OP_FRAME, val)) => {
                        let evt = val.get("evt").and_then(Value::as_str);
                        let cmd = val.get("cmd").and_then(Value::as_str);
                        if evt == Some("VOICE_SETTINGS_UPDATE")
                            || cmd == Some("GET_VOICE_SETTINGS")
                            || cmd == Some("SET_VOICE_SETTINGS")
                        {
                            if let Some((m, d)) = extract_voice_flags(&val) {
                                current_mute = m;
                                current_deaf = d;
                                state
                                    .update_discord(DiscordState {
                                        connected: true,
                                        configured: true,
                                        authenticated: true,
                                        mute: current_mute,
                                        deaf: current_deaf,
                                        status_message: Some("Connected to Discord RPC".to_string()),
                                    })
                                    .await;
                            }
                        }
                    }
                    Ok(_) => {}
                    Err(e) => return SessionExit::Disconnected(e),
                }
            }
            cmd = cmd_rx.recv() => {
                match cmd {
                    Some(DiscordCommand::ToggleMute) => {
                        let next_mute = !current_mute;
                        let nonce = Uuid::new_v4().to_string();
                        if let Err(e) = write_frame(
                            pipe,
                            OP_FRAME,
                            &json!({
                                "cmd": "SET_VOICE_SETTINGS",
                                "args": { "mute": next_mute },
                                "nonce": nonce,
                            }),
                        ).await {
                            return SessionExit::Disconnected(e);
                        }
                    }
                    Some(DiscordCommand::ToggleDeafen) => {
                        let next_deaf = !current_deaf;
                        let nonce = Uuid::new_v4().to_string();
                        if let Err(e) = write_frame(
                            pipe,
                            OP_FRAME,
                            &json!({
                                "cmd": "SET_VOICE_SETTINGS",
                                "args": { "deaf": next_deaf },
                                "nonce": nonce,
                            }),
                        ).await {
                            return SessionExit::Disconnected(e);
                        }
                    }
                    Some(DiscordCommand::Reconnect) => {
                        return SessionExit::Restart { force_authorize: false };
                    }
                    Some(DiscordCommand::ForceAuthorize) => {
                        return SessionExit::Restart { force_authorize: true };
                    }
                    None => return SessionExit::Shutdown,
                }
            }
        }
    }
}

async fn authenticate_session(
    state: &Arc<AppState>,
    pipe: &mut NamedPipeClient,
    force_authorize: bool,
) -> Result<(), String> {
    let mut cfg = state.config.read().await.discord.clone();

    if !force_authorize {
        if let Some(ref token) = cfg.access_token {
            if try_ipc_authenticate(pipe, token).await.is_ok() {
                return Ok(());
            }
        }

        if let Some(ref refresh) = cfg.refresh_token {
            if let Ok(tok) =
                exchange_refresh_token(state, &cfg.client_id, &cfg.client_secret, refresh).await
            {
                persist_discord_tokens(state, tok.access_token.clone(), tok.refresh_token.clone())
                    .await;
                if try_ipc_authenticate(pipe, &tok.access_token).await.is_ok() {
                    return Ok(());
                }
            }
        }
    }

    state
        .update_discord(DiscordState {
            connected: true,
            configured: true,
            authenticated: false,
            mute: false,
            deaf: false,
            status_message: Some("Approve authorization prompt inside Discord".to_string()),
        })
        .await;

    let auth_nonce = Uuid::new_v4().to_string();
    write_frame(
        pipe,
        OP_FRAME,
        &json!({
            "cmd": "AUTHORIZE",
            "args": {
                "client_id": cfg.client_id,
                "scopes": ["rpc", "rpc.voice.read", "rpc.voice.write"],
            },
            "nonce": auth_nonce,
        }),
    )
    .await?;

    let resp = wait_for_nonce(pipe, &auth_nonce, Duration::from_secs(90)).await?;
    if resp.get("evt").and_then(Value::as_str) == Some("ERROR") {
        let msg = resp
            .pointer("/data/message")
            .and_then(Value::as_str)
            .unwrap_or("Discord AUTHORIZE rejected");
        return Err(msg.to_string());
    }

    let code = resp
        .pointer("/data/code")
        .and_then(Value::as_str)
        .ok_or_else(|| "Discord AUTHORIZE did not return an authorization code".to_string())?;

    cfg = state.config.read().await.discord.clone();
    let tok = exchange_authorization_code(
        state,
        &cfg.client_id,
        &cfg.client_secret,
        &cfg.redirect_uri,
        code,
    )
    .await?;

    persist_discord_tokens(state, tok.access_token.clone(), tok.refresh_token.clone()).await;
    try_ipc_authenticate(pipe, &tok.access_token).await
}

async fn try_ipc_authenticate(pipe: &mut NamedPipeClient, access_token: &str) -> Result<(), String> {
    let nonce = Uuid::new_v4().to_string();
    write_frame(
        pipe,
        OP_FRAME,
        &json!({
            "cmd": "AUTHENTICATE",
            "args": { "access_token": access_token },
            "nonce": nonce,
        }),
    )
    .await?;

    let resp = wait_for_nonce(pipe, &nonce, Duration::from_secs(8)).await?;
    if resp.get("evt").and_then(Value::as_str) == Some("ERROR") {
        let msg = resp
            .pointer("/data/message")
            .and_then(Value::as_str)
            .unwrap_or("Discord AUTHENTICATE failed");
        return Err(msg.to_string());
    }
    Ok(())
}

async fn exchange_authorization_code(
    state: &Arc<AppState>,
    client_id: &str,
    client_secret: &str,
    redirect_uri: &str,
    code: &str,
) -> Result<OAuthTokenResponse, String> {
    let resp = state
        .http_client
        .post("https://discord.com/api/oauth2/token")
        .form(&[
            ("client_id", client_id),
            ("client_secret", client_secret),
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", redirect_uri),
        ])
        .send()
        .await
        .map_err(|e| format!("OAuth token request failed: {}", e))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format!(
            "Discord OAuth token exchange failed (HTTP {}): {}",
            status, body
        ));
    }

    resp.json::<OAuthTokenResponse>()
        .await
        .map_err(|e| format!("Invalid OAuth token JSON: {}", e))
}

async fn exchange_refresh_token(
    state: &Arc<AppState>,
    client_id: &str,
    client_secret: &str,
    refresh_token: &str,
) -> Result<OAuthTokenResponse, String> {
    let resp = state
        .http_client
        .post("https://discord.com/api/oauth2/token")
        .form(&[
            ("client_id", client_id),
            ("client_secret", client_secret),
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
        ])
        .send()
        .await
        .map_err(|e| format!("OAuth refresh failed: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("OAuth refresh HTTP {}", resp.status()));
    }

    resp.json::<OAuthTokenResponse>()
        .await
        .map_err(|e| format!("Invalid refresh JSON: {}", e))
}

async fn persist_discord_tokens(
    state: &Arc<AppState>,
    access_token: String,
    refresh_token: Option<String>,
) {
    let mut cfg = state.config.write().await;
    cfg.discord.access_token = Some(access_token);
    if refresh_token.is_some() {
        cfg.discord.refresh_token = refresh_token;
    }
    if let Err(e) = save_config(&cfg) {
        warn!("Failed to persist Discord tokens to config.json: {}", e);
    }
}

fn extract_voice_flags(val: &Value) -> Option<(bool, bool)> {
    let data = val.get("data")?;
    let mute = data.get("mute").and_then(Value::as_bool)?;
    let deaf = data.get("deaf").and_then(Value::as_bool)?;
    Some((mute, deaf))
}
