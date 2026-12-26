use std::time::Duration;
use tracing::warn;
use windows::core::{HSTRING, PCWSTR};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_BACK, VK_CONTROL, VK_DELETE, VK_DOWN,
    VK_END, VK_ESCAPE, VK_F1, VK_F10, VK_F11, VK_F12, VK_F13, VK_F14, VK_F15, VK_F16, VK_F17,
    VK_F18, VK_F19, VK_F2, VK_F20, VK_F21, VK_F22, VK_F23, VK_F24, VK_F3, VK_F4, VK_F5, VK_F6,
    VK_F7, VK_F8, VK_F9, VK_HOME, VK_INSERT, VK_LEFT, VK_LWIN, VK_MEDIA_NEXT_TRACK,
    VK_MEDIA_PLAY_PAUSE, VK_MEDIA_PREV_TRACK, VK_MEDIA_STOP, VK_MENU, VK_NEXT, VK_OEM_COMMA,
    VK_OEM_MINUS, VK_OEM_PERIOD, VK_OEM_PLUS, VK_PRIOR, VK_RETURN, VK_RIGHT, VK_SHIFT,
    VK_SNAPSHOT, VK_SPACE, VK_TAB, VK_UP, VK_VOLUME_DOWN, VK_VOLUME_MUTE, VK_VOLUME_UP,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

const CREATE_NO_WINDOW: u32 = 0x08000000;

/// Inject a virtual key combination using native Win32 SendInput (supports F1-F24, modifiers, media keys).
pub fn send_hotkey(keys: &[String]) -> Result<(), String> {
    if keys.is_empty() {
        return Err("Empty hotkey sequence".to_string());
    }

    let mut parsed: Vec<(VIRTUAL_KEY, bool)> = Vec::with_capacity(keys.len());
    for key in keys {
        match parse_virtual_key(key) {
            Some(vk) => parsed.push(vk),
            None => return Err(format!("Unknown key '{}'", key)),
        }
    }

    let mut down_inputs: Vec<INPUT> = Vec::with_capacity(parsed.len());
    for &(vk, extended) in &parsed {
        let flags = if extended {
            KEYEVENTF_EXTENDEDKEY
        } else {
            KEYBD_EVENT_FLAGS(0)
        };
        down_inputs.push(make_key_input(vk, flags));
    }

    let mut up_inputs: Vec<INPUT> = Vec::with_capacity(parsed.len());
    for &(vk, extended) in parsed.iter().rev() {
        let flags = if extended {
            KEYEVENTF_KEYUP | KEYEVENTF_EXTENDEDKEY
        } else {
            KEYEVENTF_KEYUP
        };
        up_inputs.push(make_key_input(vk, flags));
    }

    unsafe {
        let sent_down = SendInput(&down_inputs, std::mem::size_of::<INPUT>() as i32);
        if sent_down == 0 {
            return Err("SendInput failed on key down".to_string());
        }
        std::thread::sleep(Duration::from_millis(18));
        let sent_up = SendInput(&up_inputs, std::mem::size_of::<INPUT>() as i32);
        if sent_up == 0 {
            return Err("SendInput failed on key up".to_string());
        }
    }
    Ok(())
}

fn make_key_input(vk: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn parse_virtual_key(name: &str) -> Option<(VIRTUAL_KEY, bool)> {
    let upper = name.trim().to_ascii_uppercase();
    match upper.as_str() {
        "CTRL" | "CONTROL" | "LCTRL" => Some((VK_CONTROL, false)),
        "SHIFT" | "LSHIFT" => Some((VK_SHIFT, false)),
        "ALT" | "MENU" | "LALT" => Some((VK_MENU, false)),
        "WIN" | "META" | "SUPER" | "LWIN" => Some((VK_LWIN, true)),
        "ENTER" | "RETURN" => Some((VK_RETURN, false)),
        "ESC" | "ESCAPE" => Some((VK_ESCAPE, false)),
        "SPACE" | "SPACEBAR" => Some((VK_SPACE, false)),
        "TAB" => Some((VK_TAB, false)),
        "BACKSPACE" | "BACK" => Some((VK_BACK, false)),
        "DELETE" | "DEL" => Some((VK_DELETE, true)),
        "INSERT" | "INS" => Some((VK_INSERT, true)),
        "HOME" => Some((VK_HOME, true)),
        "END" => Some((VK_END, true)),
        "PAGEUP" | "PGUP" => Some((VK_PRIOR, true)),
        "PAGEDOWN" | "PGDN" => Some((VK_NEXT, true)),
        "UP" | "ARROWUP" => Some((VK_UP, true)),
        "DOWN" | "ARROWDOWN" => Some((VK_DOWN, true)),
        "LEFT" | "ARROWLEFT" => Some((VK_LEFT, true)),
        "RIGHT" | "ARROWRIGHT" => Some((VK_RIGHT, true)),
        "PRINTSCREEN" | "PRTSC" | "SNAPSHOT" => Some((VK_SNAPSHOT, true)),
        "PLUS" | "=" | "EQUAL" => Some((VK_OEM_PLUS, false)),
        "MINUS" | "-" => Some((VK_OEM_MINUS, false)),
        "COMMA" | "," => Some((VK_OEM_COMMA, false)),
        "PERIOD" | "." => Some((VK_OEM_PERIOD, false)),
        "VOLUMEMUTE" | "MUTE" => Some((VK_VOLUME_MUTE, true)),
        "VOLUMEUP" => Some((VK_VOLUME_UP, true)),
        "VOLUMEDOWN" => Some((VK_VOLUME_DOWN, true)),
        "MEDIAPLAYPAUSE" => Some((VK_MEDIA_PLAY_PAUSE, true)),
        "MEDIANEXT" => Some((VK_MEDIA_NEXT_TRACK, true)),
        "MEDIAPREV" => Some((VK_MEDIA_PREV_TRACK, true)),
        "MEDIASTOP" => Some((VK_MEDIA_STOP, true)),
        "F1" => Some((VK_F1, false)),
        "F2" => Some((VK_F2, false)),
        "F3" => Some((VK_F3, false)),
        "F4" => Some((VK_F4, false)),
        "F5" => Some((VK_F5, false)),
        "F6" => Some((VK_F6, false)),
        "F7" => Some((VK_F7, false)),
        "F8" => Some((VK_F8, false)),
        "F9" => Some((VK_F9, false)),
        "F10" => Some((VK_F10, false)),
        "F11" => Some((VK_F11, false)),
        "F12" => Some((VK_F12, false)),
        "F13" => Some((VK_F13, false)),
        "F14" => Some((VK_F14, false)),
        "F15" => Some((VK_F15, false)),
        "F16" => Some((VK_F16, false)),
        "F17" => Some((VK_F17, false)),
        "F18" => Some((VK_F18, false)),
        "F19" => Some((VK_F19, false)),
        "F20" => Some((VK_F20, false)),
        "F21" => Some((VK_F21, false)),
        "F22" => Some((VK_F22, false)),
        "F23" => Some((VK_F23, false)),
        "F24" => Some((VK_F24, false)),
        single if single.len() == 1 => {
            let b = single.as_bytes()[0];
            if b.is_ascii_uppercase() || b.is_ascii_digit() {
                Some((VIRTUAL_KEY(b as u16), false))
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Launch a Windows executable, URL, file, or shell target asynchronously without blocking Axum.
pub async fn launch_target(path: &str, args: &[String]) -> Result<(), String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("Empty launch target".to_string());
    }

    let is_uri = trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("mailto:")
        || trimmed.starts_with("steam://")
        || trimmed.starts_with("ms-settings:");

    if is_uri {
        let target = trimmed.to_string();
        return tokio::task::spawn_blocking(move || shell_open(&target, None))
            .await
            .map_err(|e| e.to_string())?;
    }

    let mut cmd = tokio::process::Command::new(trimmed);
    if !args.is_empty() {
        cmd.args(args);
    }

    match cmd.spawn() {
        Ok(_child) => Ok(()),
        Err(first_err) => {
            warn!(
                "Direct spawn failed for '{}' ({}), falling back to ShellExecuteW",
                trimmed, first_err
            );
            let target = trimmed.to_string();
            let joined_args = if args.is_empty() {
                None
            } else {
                Some(args.join(" "))
            };
            tokio::task::spawn_blocking(move || shell_open(&target, joined_args.as_deref()))
                .await
                .map_err(|e| e.to_string())?
        }
    }
}

/// Execute PowerShell or CMD silently without spawning a console window; returns (ok, summary).
pub async fn run_silent_script(shell: &str, script: &str) -> (bool, String) {
    let trimmed = script.trim();
    if trimmed.is_empty() {
        return (false, "Script is empty".to_string());
    }

    let mut cmd = if shell.eq_ignore_ascii_case("cmd") {
        let mut c = tokio::process::Command::new("cmd.exe");
        c.args(["/C", trimmed]);
        c
    } else {
        let mut c = tokio::process::Command::new("powershell.exe");
        c.args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            trimmed,
        ]);
        c
    };
    cmd.creation_flags(CREATE_NO_WINDOW);

    match tokio::time::timeout(Duration::from_secs(20), cmd.output()).await {
        Ok(Ok(out)) => {
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            let ok = out.status.success();
            let text = if ok {
                if stdout.is_empty() {
                    "Script completed".to_string()
                } else {
                    truncate_summary(&stdout, 110)
                }
            } else if !stderr.is_empty() {
                truncate_summary(&stderr, 110)
            } else {
                format!("Exited with code {}", out.status.code().unwrap_or(-1))
            };
            (ok, text)
        }
        Ok(Err(e)) => (false, format!("Failed to launch shell: {}", e)),
        Err(_) => (false, "Script timed out (20s limit)".to_string()),
    }
}

fn truncate_summary(s: &str, max_chars: usize) -> String {
    let single_line = s.lines().next().unwrap_or(s).trim();
    if single_line.chars().count() <= max_chars {
        single_line.to_string()
    } else {
        let mut out: String = single_line
            .chars()
            .take(max_chars.saturating_sub(1))
            .collect();
        out.push('…');
        out
    }
}

pub fn shell_open(target: &str, params: Option<&str>) -> Result<(), String> {
    let verb = HSTRING::from("open");
    let file = HSTRING::from(target);
    let parameters = params.map(HSTRING::from);
    let param_ptr = parameters
        .as_ref()
        .map(|h| PCWSTR(h.as_ptr()))
        .unwrap_or(PCWSTR::null());

    unsafe {
        let res = ShellExecuteW(
            None,
            PCWSTR(verb.as_ptr()),
            PCWSTR(file.as_ptr()),
            param_ptr,
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
        if (res.0 as isize) <= 32 {
            return Err(format!("ShellExecuteW failed with code {}", res.0 as isize));
        }
    }
    Ok(())
}
