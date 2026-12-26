use sha2::{Digest, Sha256};
use std::sync::mpsc as std_mpsc;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;
use tracing::{debug, info, warn};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession,
    GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus,
};
use windows::Storage::Streams::DataReader;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};

use crate::protocol::{MediaState, PlaybackStatus};
use crate::state::{AppState, CoverArt};

#[derive(Debug, Clone)]
pub enum MediaCommand {
    PlayPause,
    Next,
    Previous,
    Refresh,
}

pub fn spawn_media_worker(
    state: Arc<AppState>,
    mut cmd_rx: mpsc::UnboundedReceiver<MediaCommand>,
) {
    let rt_handle = tokio::runtime::Handle::current();
    let (std_tx, std_rx) = std_mpsc::channel::<MediaCommand>();

    let std_tx_cmd = std_tx.clone();
    tokio::spawn(async move {
        while let Some(cmd) = cmd_rx.recv().await {
            if std_tx_cmd.send(cmd).is_err() {
                break;
            }
        }
    });

    let state_wake = state.clone();
    let std_tx_wake = std_tx.clone();
    tokio::spawn(async move {
        loop {
            state_wake.client_connected_notify.notified().await;
            let _ = std_tx_wake.send(MediaCommand::Refresh);
        }
    });

    let _ = std::thread::Builder::new()
        .name("smtc-worker".to_string())
        .spawn(move || {
            run_smtc_thread(state, rt_handle, std_rx);
        });
}

fn run_smtc_thread(
    state: Arc<AppState>,
    rt: tokio::runtime::Handle,
    rx: std_mpsc::Receiver<MediaCommand>,
) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }

    let mut manager: Option<GlobalSystemMediaTransportControlsSessionManager> = None;
    let mut last_track_key = String::new();
    let mut last_cover_hash: Option<String> = None;

    info!("Windows SMTC media watcher started");

    loop {
        if manager.is_none() {
            match request_session_manager() {
                Ok(mgr) => manager = Some(mgr),
                Err(e) => {
                    debug!("SMTC SessionManager request failed: {}", e);
                }
            }
        }

        if let Some(ref mgr) = manager {
            if let Err(e) =
                poll_smtc_once(mgr, &state, &rt, &mut last_track_key, &mut last_cover_hash)
            {
                debug!("SMTC poll error, resetting manager: {}", e);
                manager = None;
            }
        }

        let poll_wait = if state.client_count() > 0 {
            Duration::from_millis(500)
        } else {
            Duration::from_millis(3000)
        };

        match rx.recv_timeout(poll_wait) {
            Ok(cmd) => {
                if let Some(ref mgr) = manager {
                    match cmd {
                        MediaCommand::PlayPause => execute_session_cmd(mgr, MediaCommand::PlayPause),
                        MediaCommand::Next => execute_session_cmd(mgr, MediaCommand::Next),
                        MediaCommand::Previous => execute_session_cmd(mgr, MediaCommand::Previous),
                        MediaCommand::Refresh => {}
                    }
                    if !matches!(cmd, MediaCommand::Refresh) {
                        std::thread::sleep(Duration::from_millis(90));
                    }
                }
            }
            Err(std_mpsc::RecvTimeoutError::Timeout) => {}
            Err(std_mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }

    unsafe {
        CoUninitialize();
    }
}

fn request_session_manager(
) -> windows::core::Result<GlobalSystemMediaTransportControlsSessionManager> {
    GlobalSystemMediaTransportControlsSessionManager::RequestAsync()?.get()
}

fn execute_session_cmd(
    mgr: &GlobalSystemMediaTransportControlsSessionManager,
    cmd: MediaCommand,
) {
    let session = match mgr.GetCurrentSession() {
        Ok(s) => s,
        Err(_) => return,
    };

    let res = match cmd {
        MediaCommand::PlayPause => session.TryTogglePlayPauseAsync().and_then(|op| op.get()),
        MediaCommand::Next => session.TrySkipNextAsync().and_then(|op| op.get()),
        MediaCommand::Previous => session.TrySkipPreviousAsync().and_then(|op| op.get()),
        MediaCommand::Refresh => return,
    };

    if let Err(e) = res {
        warn!("SMTC command {:?} failed: {}", cmd, e);
    }
}

fn poll_smtc_once(
    mgr: &GlobalSystemMediaTransportControlsSessionManager,
    state: &Arc<AppState>,
    rt: &tokio::runtime::Handle,
    last_track_key: &mut String,
    last_cover_hash: &mut Option<String>,
) -> windows::core::Result<()> {
    let session: GlobalSystemMediaTransportControlsSession = match mgr.GetCurrentSession() {
        Ok(s) => s,
        Err(_) => {
            if !last_track_key.is_empty() || last_cover_hash.is_some() {
                last_track_key.clear();
                *last_cover_hash = None;
                let st = state.clone();
                rt.spawn(async move {
                    *st.cover_art.write().await = None;
                    st.update_media(MediaState::default()).await;
                });
            }
            return Ok(());
        }
    };

    let app_id = session
        .SourceAppUserModelId()
        .map(|s| s.to_string_lossy())
        .unwrap_or_default();

    let status = session
        .GetPlaybackInfo()
        .and_then(|info| info.PlaybackStatus())
        .map(map_playback_status)
        .unwrap_or(PlaybackStatus::Stopped);

    let props = match session.TryGetMediaPropertiesAsync().and_then(|op| op.get()) {
        Ok(p) => p,
        Err(_) => return Ok(()),
    };

    let title = props.Title().map(|s| s.to_string_lossy()).unwrap_or_default();
    let artist = props.Artist().map(|s| s.to_string_lossy()).unwrap_or_default();
    let album = props
        .AlbumTitle()
        .map(|s| s.to_string_lossy())
        .unwrap_or_default();

    let track_key = format!("{}|{}|{}|{}", app_id, title, artist, album);

    if track_key != *last_track_key {
        *last_track_key = track_key;

        let new_art = read_thumbnail_bytes(&props);
        match new_art {
            Some(art) => {
                *last_cover_hash = Some(art.hash.clone());
                let st = state.clone();
                rt.block_on(async move {
                    *st.cover_art.write().await = Some(art);
                });
            }
            None => {
                *last_cover_hash = None;
                let st = state.clone();
                rt.block_on(async move {
                    *st.cover_art.write().await = None;
                });
            }
        }
    }

    let media_state = MediaState {
        title,
        artist,
        album,
        status,
        app_id,
        cover_hash: last_cover_hash.clone(),
    };

    let st = state.clone();
    rt.spawn(async move {
        st.update_media(media_state).await;
    });

    Ok(())
}

fn map_playback_status(
    s: GlobalSystemMediaTransportControlsSessionPlaybackStatus,
) -> PlaybackStatus {
    match s {
        GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing => PlaybackStatus::Playing,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus::Paused => PlaybackStatus::Paused,
        _ => PlaybackStatus::Stopped,
    }
}

fn read_thumbnail_bytes(
    props: &windows::Media::Control::GlobalSystemMediaTransportControlsSessionMediaProperties,
) -> Option<CoverArt> {
    let thumb_ref = props.Thumbnail().ok()?;
    let stream = thumb_ref.OpenReadAsync().ok()?.get().ok()?;
    let size = stream.Size().ok()?;
    if size == 0 || size > 8 * 1024 * 1024 {
        return None;
    }

    let input = stream.GetInputStreamAt(0).ok()?;
    let reader = DataReader::CreateDataReader(&input).ok()?;
    let loaded = reader.LoadAsync(size as u32).ok()?.get().ok()?;
    if loaded == 0 {
        return None;
    }

    let mut bytes = vec![0u8; loaded as usize];
    reader.ReadBytes(&mut bytes).ok()?;

    let mime = detect_image_mime(&bytes);
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let digest = hasher.finalize();
    let hash: String = digest[..8].iter().map(|b| format!("{:02x}", b)).collect();

    Some(CoverArt { hash, bytes, mime })
}

fn detect_image_mime(bytes: &[u8]) -> &'static str {
    if bytes.len() >= 8 && &bytes[0..8] == b"\x89PNG\r\n\x1a\n" {
        "image/png"
    } else if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        "image/jpeg"
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "image/webp"
    } else if bytes.len() >= 2 && &bytes[0..2] == b"BM" {
        "image/bmp"
    } else {
        "image/jpeg"
    }
}
