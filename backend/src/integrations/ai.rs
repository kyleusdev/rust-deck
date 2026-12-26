use chrono::Utc;
use directories::UserDirs;
use serde_json::Value;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use sysinfo::{ProcessesToUpdate, System};
use tracing::{debug, warn};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};

use crate::config::AiProviderConfig;
use crate::integrations::system::{send_hotkey, shell_open};
use crate::protocol::{AiAgentSnapshot, AiAgentStatus};
use crate::state::AppState;

const CF_UNICODETEXT: u32 = 13;
const CREATE_NO_WINDOW: u32 = 0x08000000;

pub fn spawn_ai_worker(state: Arc<AppState>) {
    tokio::spawn(async move {
        let mut sys = System::new();

        loop {
            if state.client_count() == 0 {
                tokio::select! {
                    _ = state.client_connected_notify.notified() => {},
                    _ = state.ai_refresh_notify.notified() => {},
                }
            }

            let providers = state.config.read().await.ai_providers.clone();
            sys.refresh_processes(ProcessesToUpdate::All, true);

            let running_procs: HashSet<String> = sys
                .processes()
                .values()
                .map(|p| p.name().to_string_lossy().to_ascii_lowercase())
                .collect();

            let mut snapshots = Vec::with_capacity(providers.len());
            for provider in providers.into_iter().filter(|p| p.enabled) {
                let snap = poll_provider(&state, &provider, &running_procs).await;
                snapshots.push(snap);
            }

            state.update_ai_agents(snapshots).await;

            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(15)) => {},
                _ = state.ai_refresh_notify.notified() => {},
            }
        }
    });
}

async fn poll_provider(
    state: &Arc<AppState>,
    cfg: &AiProviderConfig,
    running_procs: &HashSet<String>,
) -> AiAgentSnapshot {
    let now_iso = Utc::now().to_rfc3339();
    match cfg.kind.as_str() {
        "openai" => poll_openai(state, cfg, running_procs, now_iso).await,
        "anthropic" => poll_anthropic(state, cfg, running_procs, now_iso).await,
        "custom_rest" => poll_custom_rest(state, cfg, now_iso).await,
        "local_command" => poll_local_command(cfg, now_iso).await,
        _ => poll_local_agent(cfg, running_procs, now_iso),
    }
}

fn poll_local_agent(
    cfg: &AiProviderConfig,
    running_procs: &HashSet<String>,
    now_iso: String,
) -> AiAgentSnapshot {
    let process_running = cfg
        .process_names
        .iter()
        .any(|p| running_procs.contains(&p.trim().to_ascii_lowercase()));

    let watch_dir = cfg
        .local_path
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .or_else(|| default_local_agent_dir(&cfg.kind));

    let (session_count, recently_active, latest_label) = watch_dir
        .as_deref()
        .map(inspect_session_dir)
        .unwrap_or((0, false, None));

    let status = if recently_active {
        AiAgentStatus::Running
    } else if process_running || session_count > 0 {
        AiAgentStatus::Idle
    } else {
        AiAgentStatus::Offline
    };

    let activity = if recently_active {
        latest_label.or_else(|| Some("Active session".to_string()))
    } else if process_running {
        Some("Ready".to_string())
    } else if session_count > 0 {
        Some(format!("{} recent sessions", session_count))
    } else {
        Some("Not running".to_string())
    };

    AiAgentSnapshot {
        id: cfg.id.clone(),
        name: cfg.name.clone(),
        kind: cfg.kind.clone(),
        status,
        activity,
        model: None,
        used: None,
        limit: None,
        remaining: None,
        used_percent: None,
        unit: cfg.unit.clone(),
        resets_at: None,
        session_count: Some(session_count),
        updated_at: now_iso,
        stale: false,
        error: None,
    }
}

fn default_local_agent_dir(kind: &str) -> Option<PathBuf> {
    let home = UserDirs::new()?.home_dir().to_path_buf();
    match kind {
        "antigravity" => Some(home.join(".gemini").join("antigravity").join("brain")),
        "claude_code" => Some(home.join(".claude").join("projects")),
        "gemini" => Some(home.join(".gemini").join("tmp")),
        "opencode" => Some(home.join(".local").join("share").join("opencode")),
        _ => None,
    }
}

fn inspect_session_dir(dir: &Path) -> (u32, bool, Option<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return (0, false, None);
    };
    let mut count = 0u32;
    let mut newest: Option<(SystemTime, String)> = None;
    let now = SystemTime::now();

    for entry in entries.flatten().take(200) {
        count += 1;
        if let Ok(meta) = entry.metadata() {
            if let Ok(modified) = meta.modified() {
                let name = entry.file_name().to_string_lossy().to_string();
                match &newest {
                    None => newest = Some((modified, name)),
                    Some((prev_t, _)) if modified > *prev_t => newest = Some((modified, name)),
                    _ => {}
                }
            }
        }
    }

    let (recently_active, label) = match newest {
        Some((mtime, _name)) => {
            let age_secs = now
                .duration_since(mtime)
                .map(|d| d.as_secs())
                .unwrap_or(u64::MAX);
            if age_secs <= 180 {
                (true, Some("Working".to_string()))
            } else if age_secs <= 3600 {
                (false, Some(format!("Active {}m ago", (age_secs / 60).max(1))))
            } else {
                (false, None)
            }
        }
        None => (false, None),
    };

    (count, recently_active, label)
}

async fn poll_openai(
    state: &Arc<AppState>,
    cfg: &AiProviderConfig,
    running_procs: &HashSet<String>,
    now_iso: String,
) -> AiAgentSnapshot {
    if cfg.api_key.trim().is_empty() {
        let mut local = poll_local_agent(cfg, running_procs, now_iso);
        if local.status == AiAgentStatus::Offline {
            local.status = AiAgentStatus::Unconfigured;
            local.activity = Some("Add API key in Setup".to_string());
        }
        return local;
    }

    let url = cfg
        .endpoint_url
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("https://api.openai.com/v1/models");

    let mut req = state.http_client.get(url).bearer_auth(cfg.api_key.trim());
    for (k, v) in &cfg.headers {
        req = req.header(k, v);
    }

    match req.send().await {
        Ok(resp) => {
            let code = resp.status().as_u16();
            let rem_req = parse_header_f64(resp.headers(), "x-ratelimit-remaining-requests");
            let lim_req = parse_header_f64(resp.headers(), "x-ratelimit-limit-requests");
            let reset_str = resp
                .headers()
                .get("x-ratelimit-reset-requests")
                .and_then(|v| v.to_str().ok())
                .map(|s| s.to_string());

            let status = if code == 429 {
                AiAgentStatus::RateLimited
            } else if resp.status().is_success() {
                AiAgentStatus::Idle
            } else {
                AiAgentStatus::Offline
            };

            let (used, limit, remaining, used_percent) = derive_usage(None, lim_req, rem_req, None);
            AiAgentSnapshot {
                id: cfg.id.clone(),
                name: cfg.name.clone(),
                kind: cfg.kind.clone(),
                status,
                activity: Some(if code == 429 {
                    "Rate limited".to_string()
                } else if resp.status().is_success() {
                    "API healthy".to_string()
                } else {
                    format!("HTTP {}", code)
                }),
                model: None,
                used,
                limit,
                remaining,
                used_percent,
                unit: cfg.unit.clone().or_else(|| Some("req".to_string())),
                resets_at: reset_str,
                session_count: None,
                updated_at: now_iso,
                stale: false,
                error: if resp.status().is_success() {
                    None
                } else {
                    Some(format!("HTTP {}", code))
                },
            }
        }
        Err(e) => error_snapshot(cfg, now_iso, e.to_string()),
    }
}

async fn poll_anthropic(
    state: &Arc<AppState>,
    cfg: &AiProviderConfig,
    running_procs: &HashSet<String>,
    now_iso: String,
) -> AiAgentSnapshot {
    if cfg.api_key.trim().is_empty() {
        let mut local = poll_local_agent(cfg, running_procs, now_iso);
        if local.status == AiAgentStatus::Offline {
            local.status = AiAgentStatus::Unconfigured;
            local.activity = Some("Add API key in Setup".to_string());
        }
        return local;
    }

    let url = cfg
        .endpoint_url
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("https://api.anthropic.com/v1/models");

    let mut req = state
        .http_client
        .get(url)
        .header("x-api-key", cfg.api_key.trim())
        .header("anthropic-version", "2023-06-01");
    for (k, v) in &cfg.headers {
        req = req.header(k, v);
    }

    match req.send().await {
        Ok(resp) => {
            let code = resp.status().as_u16();
            let rem = parse_header_f64(resp.headers(), "anthropic-ratelimit-requests-remaining");
            let lim = parse_header_f64(resp.headers(), "anthropic-ratelimit-requests-limit");
            let resets_at = resp
                .headers()
                .get("anthropic-ratelimit-requests-reset")
                .and_then(|v| v.to_str().ok())
                .map(|s| s.to_string());

            let status = if code == 429 {
                AiAgentStatus::RateLimited
            } else if resp.status().is_success() {
                AiAgentStatus::Idle
            } else {
                AiAgentStatus::Offline
            };

            let (used, limit, remaining, used_percent) = derive_usage(None, lim, rem, None);
            AiAgentSnapshot {
                id: cfg.id.clone(),
                name: cfg.name.clone(),
                kind: cfg.kind.clone(),
                status,
                activity: Some(if code == 429 {
                    "Rate limited".to_string()
                } else if resp.status().is_success() {
                    "API ready".to_string()
                } else {
                    format!("HTTP {}", code)
                }),
                model: None,
                used,
                limit,
                remaining,
                used_percent,
                unit: cfg.unit.clone().or_else(|| Some("req".to_string())),
                resets_at,
                session_count: None,
                updated_at: now_iso,
                stale: false,
                error: if resp.status().is_success() {
                    None
                } else {
                    Some(format!("HTTP {}", code))
                },
            }
        }
        Err(e) => error_snapshot(cfg, now_iso, e.to_string()),
    }
}

async fn poll_custom_rest(
    state: &Arc<AppState>,
    cfg: &AiProviderConfig,
    now_iso: String,
) -> AiAgentSnapshot {
    let Some(url) = cfg.endpoint_url.as_deref().filter(|s| !s.trim().is_empty()) else {
        return AiAgentSnapshot {
            id: cfg.id.clone(),
            name: cfg.name.clone(),
            kind: cfg.kind.clone(),
            status: AiAgentStatus::Unconfigured,
            activity: Some("Configure endpoint URL".to_string()),
            model: None,
            used: None,
            limit: cfg.budget_limit,
            remaining: None,
            used_percent: None,
            unit: cfg.unit.clone(),
            resets_at: None,
            session_count: None,
            updated_at: now_iso,
            stale: false,
            error: None,
        };
    };

    let mut req = state.http_client.get(url);
    if !cfg.api_key.trim().is_empty() {
        req = req.bearer_auth(cfg.api_key.trim());
    }
    for (k, v) in &cfg.headers {
        req = req.header(k, v);
    }

    match req.send().await {
        Ok(resp) => {
            let status_code = resp.status();
            let text = resp.text().await.unwrap_or_default();
            let json = serde_json::from_str::<Value>(&text).unwrap_or(Value::Null);

            let raw_used = cfg
                .json_path_used
                .as_deref()
                .and_then(|p| json_path_f64(&json, p));
            let raw_limit = cfg
                .json_path_limit
                .as_deref()
                .and_then(|p| json_path_f64(&json, p))
                .or(cfg.budget_limit);
            let raw_status = cfg
                .json_path_status
                .as_deref()
                .and_then(|p| json_path_str(&json, p));
            let resets_at = cfg
                .json_path_resets_at
                .as_deref()
                .and_then(|p| json_path_str(&json, p));

            let (used, limit, remaining, used_percent) = derive_usage(raw_used, raw_limit, None, None);

            let status = if status_code.as_u16() == 429 {
                AiAgentStatus::RateLimited
            } else if !status_code.is_success() {
                AiAgentStatus::Offline
            } else {
                match raw_status.as_deref().map(|s| s.to_ascii_lowercase()).as_deref() {
                    Some("running") | Some("active") | Some("working") => AiAgentStatus::Running,
                    Some("waiting") => AiAgentStatus::Waiting,
                    Some("rate_limited") | Some("limited") => AiAgentStatus::RateLimited,
                    Some("offline") | Some("error") => AiAgentStatus::Offline,
                    _ => AiAgentStatus::Idle,
                }
            };

            AiAgentSnapshot {
                id: cfg.id.clone(),
                name: cfg.name.clone(),
                kind: cfg.kind.clone(),
                status,
                activity: raw_status.or_else(|| Some("Online".to_string())),
                model: None,
                used,
                limit,
                remaining,
                used_percent,
                unit: cfg.unit.clone(),
                resets_at,
                session_count: None,
                updated_at: now_iso,
                stale: false,
                error: if status_code.is_success() {
                    None
                } else {
                    Some(format!("HTTP {}", status_code.as_u16()))
                },
            }
        }
        Err(e) => error_snapshot(cfg, now_iso, e.to_string()),
    }
}

async fn poll_local_command(cfg: &AiProviderConfig, now_iso: String) -> AiAgentSnapshot {
    let Some(cmd_str) = cfg.command.as_deref().filter(|s| !s.trim().is_empty()) else {
        return AiAgentSnapshot {
            id: cfg.id.clone(),
            name: cfg.name.clone(),
            kind: cfg.kind.clone(),
            status: AiAgentStatus::Unconfigured,
            activity: Some("Configure command".to_string()),
            model: None,
            used: None,
            limit: None,
            remaining: None,
            used_percent: None,
            unit: cfg.unit.clone(),
            resets_at: None,
            session_count: None,
            updated_at: now_iso,
            stale: false,
            error: None,
        };
    };

    let output = tokio::time::timeout(
        Duration::from_secs(6),
        tokio::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                cmd_str,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output(),
    )
    .await;

    match output {
        Ok(Ok(out)) => {
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if let Ok(json) = serde_json::from_str::<Value>(&stdout) {
                let raw_used = json.get("used").and_then(Value::as_f64);
                let raw_limit = json.get("limit").and_then(Value::as_f64).or(cfg.budget_limit);
                let raw_pct = json.get("usedPercent").and_then(Value::as_f64);
                let (used, limit, remaining, used_percent) =
                    derive_usage(raw_used, raw_limit, None, raw_pct);
                let status = match json
                    .get("status")
                    .and_then(Value::as_str)
                    .map(|s| s.to_ascii_lowercase())
                    .as_deref()
                {
                    Some("running") => AiAgentStatus::Running,
                    Some("waiting") => AiAgentStatus::Waiting,
                    Some("rate_limited") => AiAgentStatus::RateLimited,
                    Some("offline") => AiAgentStatus::Offline,
                    _ => AiAgentStatus::Idle,
                };
                return AiAgentSnapshot {
                    id: cfg.id.clone(),
                    name: cfg.name.clone(),
                    kind: cfg.kind.clone(),
                    status,
                    activity: json
                        .get("activity")
                        .and_then(Value::as_str)
                        .map(|s| s.to_string()),
                    model: json
                        .get("model")
                        .and_then(Value::as_str)
                        .map(|s| s.to_string()),
                    used,
                    limit,
                    remaining,
                    used_percent,
                    unit: cfg.unit.clone(),
                    resets_at: json
                        .get("resetsAt")
                        .and_then(Value::as_str)
                        .map(|s| s.to_string()),
                    session_count: None,
                    updated_at: now_iso,
                    stale: false,
                    error: None,
                };
            }
            AiAgentSnapshot {
                id: cfg.id.clone(),
                name: cfg.name.clone(),
                kind: cfg.kind.clone(),
                status: if out.status.success() {
                    AiAgentStatus::Idle
                } else {
                    AiAgentStatus::Offline
                },
                activity: Some(if stdout.is_empty() {
                    "OK".to_string()
                } else {
                    stdout.chars().take(48).collect()
                }),
                model: None,
                used: None,
                limit: None,
                remaining: None,
                used_percent: None,
                unit: cfg.unit.clone(),
                resets_at: None,
                session_count: None,
                updated_at: now_iso,
                stale: false,
                error: None,
            }
        }
        _ => error_snapshot(cfg, now_iso, "Command timed out or failed".to_string()),
    }
}

fn derive_usage(
    used: Option<f64>,
    limit: Option<f64>,
    remaining: Option<f64>,
    used_percent: Option<f64>,
) -> (Option<f64>, Option<f64>, Option<f64>, Option<f64>) {
    let total = limit.or_else(|| match (used, remaining) {
        (Some(u), Some(r)) => Some(u + r),
        _ => None,
    });
    let eff_used = used.or_else(|| match (total, remaining) {
        (Some(t), Some(r)) => Some((t - r).max(0.0)),
        _ => None,
    });
    let eff_rem = remaining.or_else(|| match (total, eff_used) {
        (Some(t), Some(u)) => Some((t - u).max(0.0)),
        _ => None,
    });
    let pct = used_percent.or_else(|| match (eff_used, total) {
        (Some(u), Some(t)) if t > 0.0 => Some(((u / t) * 100.0).max(0.0)),
        _ => None,
    });
    (eff_used, total, eff_rem, pct)
}

fn error_snapshot(cfg: &AiProviderConfig, now_iso: String, err: String) -> AiAgentSnapshot {
    AiAgentSnapshot {
        id: cfg.id.clone(),
        name: cfg.name.clone(),
        kind: cfg.kind.clone(),
        status: AiAgentStatus::Offline,
        activity: Some("Unavailable".to_string()),
        model: None,
        used: None,
        limit: cfg.budget_limit,
        remaining: None,
        used_percent: None,
        unit: cfg.unit.clone(),
        resets_at: None,
        session_count: None,
        updated_at: now_iso,
        stale: true,
        error: Some(err),
    }
}

fn parse_header_f64(headers: &reqwest::header::HeaderMap, name: &str) -> Option<f64> {
    headers
        .get(name)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<f64>().ok())
}

fn json_path_f64(val: &Value, path: &str) -> Option<f64> {
    let mut cur = val;
    for seg in path.split('.').map(str::trim).filter(|s| !s.is_empty()) {
        cur = if let Ok(i) = seg.parse::<usize>() {
            cur.get(i)?
        } else {
            cur.get(seg)?
        };
    }
    cur.as_f64()
        .or_else(|| cur.as_str().and_then(|s| s.parse::<f64>().ok()))
}

fn json_path_str(val: &Value, path: &str) -> Option<String> {
    let mut cur = val;
    for seg in path.split('.').map(str::trim).filter(|s| !s.is_empty()) {
        cur = if let Ok(i) = seg.parse::<usize>() {
            cur.get(i)?
        } else {
            cur.get(seg)?
        };
    }
    match cur {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn read_clipboard_text() -> Option<String> {
    unsafe {
        if OpenClipboard(None).is_err() {
            return None;
        }
        let result = (|| {
            let handle = GetClipboardData(CF_UNICODETEXT).ok()?;
            let ptr = GlobalLock(windows::Win32::Foundation::HGLOBAL(handle.0)) as *const u16;
            if ptr.is_null() {
                return None;
            }
            let mut len = 0usize;
            while *ptr.add(len) != 0 {
                len += 1;
                if len > 1_000_000 {
                    break;
                }
            }
            let slice = std::slice::from_raw_parts(ptr, len);
            let text = String::from_utf16_lossy(slice);
            let _ = GlobalUnlock(windows::Win32::Foundation::HGLOBAL(handle.0));
            Some(text)
        })();
        let _ = CloseClipboard();
        result
    }
}

fn write_clipboard_text(text: &str) -> Result<(), String> {
    unsafe {
        let mut opened = false;
        for _ in 0..5 {
            if OpenClipboard(None).is_ok() {
                opened = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(12));
        }
        if !opened {
            return Err("Could not open Windows clipboard".to_string());
        }

        let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        let byte_len = wide.len() * std::mem::size_of::<u16>();

        let res = (|| -> Result<(), String> {
            EmptyClipboard().map_err(|e| format!("EmptyClipboard failed: {}", e))?;
            let hglobal = GlobalAlloc(GMEM_MOVEABLE, byte_len)
                .map_err(|e| format!("GlobalAlloc failed: {}", e))?;
            let dst = GlobalLock(hglobal) as *mut u16;
            if dst.is_null() {
                return Err("GlobalLock returned null".to_string());
            }
            std::ptr::copy_nonoverlapping(wide.as_ptr(), dst, wide.len());
            let _ = GlobalUnlock(hglobal);
            SetClipboardData(CF_UNICODETEXT, HANDLE(hglobal.0))
                .map_err(|e| format!("SetClipboardData failed: {}", e))?;
            Ok(())
        })();

        let _ = CloseClipboard();
        res
    }
}

pub fn inject_ai_prompt(
    text: &str,
    auto_submit: bool,
    restore_clipboard: bool,
) -> Result<(), String> {
    if text.is_empty() {
        return Err("Prompt text is empty".to_string());
    }

    let previous = if restore_clipboard {
        read_clipboard_text()
    } else {
        None
    };

    write_clipboard_text(text)?;
    std::thread::sleep(Duration::from_millis(25));

    send_hotkey(&["Ctrl".to_string(), "V".to_string()])?;

    if auto_submit {
        std::thread::sleep(Duration::from_millis(45));
        send_hotkey(&["Enter".to_string()])?;
    }

    if let Some(prev) = previous {
        std::thread::sleep(Duration::from_millis(150));
        if let Err(e) = write_clipboard_text(&prev) {
            debug!("Failed to restore previous clipboard contents: {}", e);
        }
    }

    Ok(())
}

pub async fn open_workspace(path: &str, ide: &str) -> Result<(), String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("Workspace path is empty".to_string());
    }

    let ide_lower = ide.trim().to_ascii_lowercase();
    match ide_lower.as_str() {
        "terminal" | "wt" => tokio::process::Command::new("wt.exe")
            .args(["-d", trimmed])
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("Failed to launch Windows Terminal: {}", e)),
        "explorer" => {
            let p = trimmed.to_string();
            tokio::task::spawn_blocking(move || shell_open(&p, None))
                .await
                .map_err(|e| e.to_string())?
        }
        "vscode" | "code" => spawn_cli_launcher("code", trimmed).await,
        "cursor" => spawn_cli_launcher("cursor", trimmed).await,
        "antigravity" | "agy" => {
            if spawn_cli_launcher("antigravity", trimmed).await.is_ok() {
                Ok(())
            } else {
                spawn_cli_launcher("agy", trimmed).await
            }
        }
        custom => spawn_cli_launcher(custom, trimmed).await,
    }
}

async fn spawn_cli_launcher(cli: &str, target_path: &str) -> Result<(), String> {
    let res = tokio::process::Command::new("cmd.exe")
        .args(["/C", cli, target_path])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
    match res {
        Ok(_) => Ok(()),
        Err(e) => {
            warn!("Launcher '{}' failed: {}", cli, e);
            Err(format!("Failed to launch '{}' for '{}': {}", cli, target_path, e))
        }
    }
}
