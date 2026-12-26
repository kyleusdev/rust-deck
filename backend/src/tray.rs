use std::sync::Arc;
use tracing::{info, warn};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, PostQuitMessage, TranslateMessage, MSG,
};

use crate::config::{config_dir, is_autostart_enabled, set_autostart_enabled};
use crate::integrations::system::shell_open;
use crate::server::detect_lan_ip;
use crate::state::AppState;

pub fn run_tray_loop(state: Arc<AppState>, port: u16) {
    let lan_ip = detect_lan_ip();
    let deck_addr = format!("DeckDaemon v3 — {}:{}", lan_ip, port);
    let setup_url = format!("http://127.0.0.1:{}/setup", port);

    let menu = Menu::new();
    let header_item = MenuItem::new(&deck_addr, false, None);
    let show_qr_item = MenuItem::new("Open Host Studio / Pairing QR", true, None);
    let open_config_item = MenuItem::new("Open Config Folder", true, None);
    let autostart_item =
        CheckMenuItem::new("Start with Windows", true, is_autostart_enabled(), None);
    let restart_item = MenuItem::new("Restart", true, None);
    let quit_item = MenuItem::new("Quit", true, None);

    let _ = menu.append(&header_item);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&show_qr_item);
    let _ = menu.append(&open_config_item);
    let _ = menu.append(&autostart_item);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&restart_item);
    let _ = menu.append(&quit_item);

    let icon = build_tray_icon();
    let _tray = match TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip(format!("DeckDaemon ({}:{})", lan_ip, port))
        .with_icon(icon)
        .build()
    {
        Ok(t) => t,
        Err(e) => {
            warn!("Failed to create Windows system tray icon: {}", e);
            return;
        }
    };

    let show_qr_id = show_qr_item.id().clone();
    let open_config_id = open_config_item.id().clone();
    let autostart_id = autostart_item.id().clone();
    let restart_id = restart_item.id().clone();
    let quit_id = quit_item.id().clone();

    let menu_rx = MenuEvent::receiver();
    let tray_rx = TrayIconEvent::receiver();

    info!("Windows system tray active (http://{}:{})", lan_ip, port);

    unsafe {
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);

            while let Ok(event) = tray_rx.try_recv() {
                if let TrayIconEvent::DoubleClick {
                    button: MouseButton::Left,
                    ..
                }
                | TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } = event
                {
                    let _ = shell_open(&setup_url, None);
                }
            }

            while let Ok(event) = menu_rx.try_recv() {
                if event.id == show_qr_id {
                    let _ = shell_open(&setup_url, None);
                } else if event.id == open_config_id {
                    let dir = config_dir().display().to_string();
                    let _ = shell_open(&dir, None);
                } else if event.id == autostart_id {
                    let next = autostart_item.is_checked();
                    if let Err(e) = set_autostart_enabled(next) {
                        warn!("Failed to toggle Windows startup: {}", e);
                        autostart_item.set_checked(!next);
                    }
                } else if event.id == restart_id {
                    info!("Restart requested from system tray");
                    if let Ok(exe) = std::env::current_exe() {
                        let _ = std::process::Command::new(exe)
                            .arg("--restart-wait")
                            .spawn();
                    }
                    state.shutdown_notify.notify_waiters();
                    PostQuitMessage(0);
                } else if event.id == quit_id {
                    info!("Quit requested from system tray");
                    state.shutdown_notify.notify_waiters();
                    PostQuitMessage(0);
                }
            }
        }
    }
}

fn build_tray_icon() -> Icon {
    const SIZE: usize = 32;
    let mut rgba = vec![0u8; SIZE * SIZE * 4];

    let set_px = |buf: &mut [u8], x: usize, y: usize, color: [u8; 4]| {
        if x < SIZE && y < SIZE {
            let i = (y * SIZE + x) * 4;
            buf[i..i + 4].copy_from_slice(&color);
        }
    };

    let bg = [11, 11, 14, 255];
    let border = [64, 64, 74, 255];
    let key_fill = [32, 32, 38, 255];
    let alert_fill = [42, 18, 21, 255];
    let alert_border = [225, 29, 72, 255];
    let emerald = [16, 185, 129, 255];

    for y in 1..SIZE - 1 {
        for x in 1..SIZE - 1 {
            let corner = (x <= 2 || x >= SIZE - 3) && (y <= 2 || y >= SIZE - 3);
            if corner {
                continue;
            }
            let is_edge = x == 1 || x == SIZE - 2 || y == 1 || y == SIZE - 2;
            set_px(&mut rgba, x, y, if is_edge { border } else { bg });
        }
    }

    let rects = [
        (5..14, 5..14, false),
        (18..27, 5..14, false),
        (5..14, 18..27, false),
        (18..27, 18..27, true),
    ];

    for (xr, yr, is_alert) in rects {
        let x0 = xr.start;
        let x1 = xr.end - 1;
        let y0 = yr.start;
        let y1 = yr.end - 1;
        for y in yr {
            for x in xr.clone() {
                let is_edge = x == x0 || x == x1 || y == y0 || y == y1;
                let color = if is_alert {
                    if is_edge {
                        alert_border
                    } else {
                        alert_fill
                    }
                } else if is_edge {
                    border
                } else {
                    key_fill
                };
                set_px(&mut rgba, x, y, color);
            }
        }
    }

    set_px(&mut rgba, 11, 7, emerald);
    set_px(&mut rgba, 12, 7, emerald);
    set_px(&mut rgba, 24, 20, alert_border);
    set_px(&mut rgba, 25, 20, alert_border);

    Icon::from_rgba(rgba, SIZE as u32, SIZE as u32).expect("valid RGBA icon")
}
