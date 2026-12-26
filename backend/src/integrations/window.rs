use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tracing::debug;
use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId,
};

use crate::state::AppState;

#[derive(Debug, Clone, Default)]
pub struct ForegroundWindowInfo {
    pub pid: u32,
    pub process_name: String,
    pub title: String,
    pub is_fullscreen: bool,
}

/// Resolve an executable file name (e.g., "Code.exe") from a Windows PID without elevation.
pub fn process_name_from_pid(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = vec![0u16; 512];
        let mut size = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_FORMAT(0),
            PWSTR(buf.as_mut_ptr()),
            &mut size,
        )
        .is_ok();
        let _ = CloseHandle(handle);

        if !ok || size == 0 {
            return None;
        }
        let full_path = String::from_utf16_lossy(&buf[..size as usize]);
        Path::new(&full_path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
    }
}

/// Inspect the current Windows foreground window (process name, PID, title, fullscreen check).
pub fn query_foreground_window() -> ForegroundWindowInfo {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return ForegroundWindowInfo::default();
        }

        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));

        let process_name = process_name_from_pid(pid).unwrap_or_default();

        let mut title_buf = [0u16; 256];
        let title_len = GetWindowTextW(hwnd, &mut title_buf);
        let title = if title_len > 0 {
            String::from_utf16_lossy(&title_buf[..title_len as usize])
        } else {
            String::new()
        };

        let mut win_rect = RECT::default();
        let mut is_fullscreen = false;
        if GetWindowRect(hwnd, &mut win_rect).is_ok() {
            let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if GetMonitorInfoW(hmon, &mut mi).as_bool() {
                let mr = mi.rcMonitor;
                let tol = 4;
                is_fullscreen = win_rect.left <= mr.left + tol
                    && win_rect.top <= mr.top + tol
                    && win_rect.right >= mr.right - tol
                    && win_rect.bottom >= mr.bottom - tol
                    && (win_rect.right - win_rect.left) >= 640
                    && (win_rect.bottom - win_rect.top) >= 480;
            }
        }

        ForegroundWindowInfo {
            pid,
            process_name,
            title,
            is_fullscreen,
        }
    }
}

/// Active window watcher: tracks foreground process and performs automatic profile switching.
pub fn spawn_window_watcher(state: Arc<AppState>) {
    tokio::spawn(async move {
        let mut last_process = String::new();
        let mut last_auto_profile: Option<(String, bool)> = None;

        loop {
            if state.client_count() == 0 {
                state.client_connected_notify.notified().await;
            }

            let info = tokio::task::spawn_blocking(query_foreground_window)
                .await
                .unwrap_or_default();

            if !info.process_name.is_empty() && info.process_name != last_process {
                last_process = info.process_name.clone();
                *state.focused_process.write().await = info.process_name.clone();
                *state.focused_pid.write().await = info.pid;

                state
                    .set_variables_batch(vec![
                        ("window.process".into(), info.process_name.clone()),
                        ("window.title".into(), info.title.clone()),
                    ])
                    .await;

                if !state.is_profile_pinned() {
                    let proc_lower = info.process_name.to_ascii_lowercase();
                    let matched = {
                        let layout = state.layout.read().await;
                        layout
                            .profiles
                            .iter()
                            .find(|p| {
                                p.auto_switch_processes
                                    .iter()
                                    .any(|rule| rule.trim().to_ascii_lowercase() == proc_lower)
                            })
                            .map(|p| (p.id.clone(), p.return_on_focus_loss))
                    };

                    if let Some((profile_id, return_on_loss)) = matched {
                        debug!(
                            "Auto-switching profile to {} for process {}",
                            profile_id, info.process_name
                        );
                        state
                            .switch_profile(&profile_id, true, Some(info.process_name.clone()))
                            .await;
                        last_auto_profile = Some((profile_id, return_on_loss));
                    } else if let Some((ref prev_id, true)) = last_auto_profile {
                        let fallback_id = {
                            let layout = state.layout.read().await;
                            layout.profiles.first().map(|p| p.id.clone())
                        };
                        if let Some(def_id) = fallback_id {
                            if &def_id != prev_id {
                                state.switch_profile(&def_id, true, None).await;
                            }
                        }
                        last_auto_profile = None;
                    }
                }
            }

            tokio::time::sleep(Duration::from_millis(450)).await;
        }
    });
}
