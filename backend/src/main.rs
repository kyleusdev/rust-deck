#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod integrations;
mod protocol;
mod server;
mod state;
mod tray;

use std::net::SocketAddr;
use std::time::Duration;
use tokio::sync::mpsc;
use tracing::{error, info};

use crate::integrations::ai::spawn_ai_worker;
use crate::integrations::audio::spawn_audio_worker;
use crate::integrations::discord::spawn_discord_worker;
use crate::integrations::media::spawn_media_worker;
use crate::integrations::telemetry::spawn_telemetry_worker;
use crate::integrations::weather::spawn_weather_worker;
use crate::integrations::window::spawn_window_watcher;
use crate::server::{build_router, detect_lan_ip};
use crate::state::AppState;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "deck_daemon=info,tower_http=warn".into()),
        )
        .init();

    // If launched via tray "Restart", wait briefly so the exiting instance releases the TCP port.
    if std::env::args().any(|a| a == "--restart-wait") {
        std::thread::sleep(Duration::from_millis(750));
    }

    let (discord_cmd_tx, discord_cmd_rx) = mpsc::unbounded_channel();
    let (media_cmd_tx, media_cmd_rx) = mpsc::unbounded_channel();
    let (audio_cmd_tx, audio_cmd_rx) = mpsc::unbounded_channel();

    let app_state = AppState::new(discord_cmd_tx, media_cmd_tx, audio_cmd_tx);
    let port = {
        let cfg = app_state.config.blocking_read();
        cfg.port
    };

    let server_state = app_state.clone();
    let server_thread = std::thread::Builder::new()
        .name("deck-runtime".to_string())
        .spawn(move || {
            let rt = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .expect("failed to build Tokio runtime");

            rt.block_on(async move {
                spawn_media_worker(server_state.clone(), media_cmd_rx);
                spawn_audio_worker(server_state.clone(), audio_cmd_rx);
                spawn_window_watcher(server_state.clone());
                spawn_telemetry_worker(server_state.clone());
                spawn_discord_worker(server_state.clone(), discord_cmd_rx);
                spawn_ai_worker(server_state.clone());
                spawn_weather_worker(server_state.clone());

                let router = build_router(server_state.clone());
                let bind_addr = SocketAddr::from(([0, 0, 0, 0], port));

                match tokio::net::TcpListener::bind(bind_addr).await {
                    Ok(listener) => {
                        let lan_ip = detect_lan_ip();
                        info!("DeckDaemon v3 listening on http://{}:{}", lan_ip, port);
                        info!("Host Studio available at http://127.0.0.1:{}/setup", port);

                        let shutdown_state = server_state.clone();
                        let server = axum::serve(
                            listener,
                            router.into_make_service_with_connect_info::<SocketAddr>(),
                        )
                        .with_graceful_shutdown(async move {
                            tokio::select! {
                                _ = shutdown_state.shutdown_notify.notified() => {},
                                _ = tokio::signal::ctrl_c() => {},
                            }
                            info!("Shutting down HTTP/WebSocket server...");
                        });

                        if let Err(e) = server.await {
                            error!("Server error: {}", e);
                        }
                    }
                    Err(e) => {
                        error!("Failed to bind {}: {}", bind_addr, e);
                    }
                }
            });
        })
        .expect("failed to spawn Tokio runtime thread");

    // Run native Windows system tray event loop on the main thread until Quit / Restart.
    tray::run_tray_loop(app_state.clone(), port);

    app_state.shutdown_notify.notify_waiters();
    let _ = server_thread.join();
}
