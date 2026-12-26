use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use tokio::sync::{broadcast, mpsc, Notify, RwLock};

use crate::config::{load_config, load_layout, AppConfig, DeckLayout};
use crate::integrations::audio::AudioCommand;
use crate::integrations::discord::DiscordCommand;
use crate::integrations::media::MediaCommand;
use crate::protocol::{
    AiAgentSnapshot, AudioDeviceInfo, AudioSessionInfo, AudioState, DiscordState, FullStatePayload,
    MediaState, ProfileSwitchPayload, ServerMessage, SystemTelemetry, ToastPayload, WeatherState,
};

#[derive(Debug, Clone)]
pub struct CoverArt {
    pub hash: String,
    pub bytes: Vec<u8>,
    pub mime: &'static str,
}

pub struct AppState {
    pub config: RwLock<AppConfig>,
    pub layout: RwLock<DeckLayout>,
    pub active_profile_id: RwLock<String>,
    pub profile_pinned: AtomicBool,
    pub focused_process: RwLock<String>,
    pub focused_pid: RwLock<u32>,
    pub discord: RwLock<DiscordState>,
    pub media: RwLock<MediaState>,
    pub audio: RwLock<AudioState>,
    pub audio_sessions: RwLock<Vec<AudioSessionInfo>>,
    pub audio_devices: RwLock<Vec<AudioDeviceInfo>>,
    pub system: RwLock<SystemTelemetry>,
    pub ai_agents: RwLock<Vec<AiAgentSnapshot>>,
    pub weather: RwLock<WeatherState>,
    pub variables: RwLock<HashMap<String, String>>,
    pub cover_art: RwLock<Option<CoverArt>>,
    pub tx: broadcast::Sender<ServerMessage>,
    pub active_clients: AtomicUsize,
    pub client_connected_notify: Notify,
    pub ai_refresh_notify: Notify,
    pub weather_refresh_notify: Notify,
    pub discord_cmd_tx: mpsc::UnboundedSender<DiscordCommand>,
    pub media_cmd_tx: mpsc::UnboundedSender<MediaCommand>,
    pub audio_cmd_tx: mpsc::UnboundedSender<AudioCommand>,
    pub http_client: reqwest::Client,
    pub shutdown_notify: Notify,
}

impl AppState {
    pub fn new(
        discord_cmd_tx: mpsc::UnboundedSender<DiscordCommand>,
        media_cmd_tx: mpsc::UnboundedSender<MediaCommand>,
        audio_cmd_tx: mpsc::UnboundedSender<AudioCommand>,
    ) -> Arc<Self> {
        let config = load_config();
        let layout = load_layout();
        let active_profile_id = layout.active_profile_id.clone();
        let (tx, _) = broadcast::channel(256);

        let initial_discord = DiscordState {
            connected: false,
            configured: config.discord.is_configured(),
            authenticated: false,
            mute: false,
            deaf: false,
            status_message: Some(if config.discord.is_configured() {
                "Waiting for Discord client".to_string()
            } else {
                "RPC not configured".to_string()
            }),
        };

        let mut initial_vars = config.custom_variables.clone();
        initial_vars.insert("discord.mute".to_string(), "false".to_string());
        initial_vars.insert("discord.deaf".to_string(), "false".to_string());
        initial_vars.insert("discord.connected".to_string(), "false".to_string());
        initial_vars.insert("audio.volume".to_string(), "50".to_string());
        initial_vars.insert("audio.muted".to_string(), "false".to_string());
        initial_vars.insert("audio.device".to_string(), "Default Audio".to_string());
        initial_vars.insert("sys.cpu".to_string(), "0.0".to_string());
        initial_vars.insert("sys.ram".to_string(), "0.0".to_string());

        let http_client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(12))
            .user_agent("DeckDaemon/3.0")
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());

        Arc::new(Self {
            config: RwLock::new(config),
            layout: RwLock::new(layout),
            active_profile_id: RwLock::new(active_profile_id),
            profile_pinned: AtomicBool::new(false),
            focused_process: RwLock::new(String::new()),
            focused_pid: RwLock::new(0),
            discord: RwLock::new(initial_discord),
            media: RwLock::new(MediaState::default()),
            audio: RwLock::new(AudioState::default()),
            audio_sessions: RwLock::new(Vec::new()),
            audio_devices: RwLock::new(Vec::new()),
            system: RwLock::new(SystemTelemetry::default()),
            ai_agents: RwLock::new(Vec::new()),
            weather: RwLock::new(WeatherState::default()),
            variables: RwLock::new(initial_vars),
            cover_art: RwLock::new(None),
            tx,
            active_clients: AtomicUsize::new(0),
            client_connected_notify: Notify::new(),
            ai_refresh_notify: Notify::new(),
            weather_refresh_notify: Notify::new(),
            discord_cmd_tx,
            media_cmd_tx,
            audio_cmd_tx,
            http_client,
            shutdown_notify: Notify::new(),
        })
    }

    pub fn client_count(&self) -> usize {
        self.active_clients.load(Ordering::Relaxed)
    }

    pub fn increment_clients(&self) -> usize {
        let prev = self.active_clients.fetch_add(1, Ordering::SeqCst);
        if prev == 0 {
            self.client_connected_notify.notify_waiters();
        }
        prev + 1
    }

    pub fn decrement_clients(&self) -> usize {
        self.active_clients
            .fetch_sub(1, Ordering::SeqCst)
            .saturating_sub(1)
    }

    pub fn is_profile_pinned(&self) -> bool {
        self.profile_pinned.load(Ordering::Relaxed)
    }

    pub fn set_profile_pinned(&self, pinned: bool) {
        self.profile_pinned.store(pinned, Ordering::SeqCst);
    }

    pub async fn full_state(&self) -> FullStatePayload {
        FullStatePayload {
            layout: self.layout.read().await.clone(),
            active_profile_id: self.active_profile_id.read().await.clone(),
            profile_pinned: self.is_profile_pinned(),
            focused_process: self.focused_process.read().await.clone(),
            discord: self.discord.read().await.clone(),
            media: self.media.read().await.clone(),
            audio: self.audio.read().await.clone(),
            audio_sessions: self.audio_sessions.read().await.clone(),
            audio_devices: self.audio_devices.read().await.clone(),
            system: self.system.read().await.clone(),
            ai_agents: self.ai_agents.read().await.clone(),
            weather: self.weather.read().await.clone(),
            variables: self.variables.read().await.clone(),
        }
    }

    pub fn broadcast(&self, msg: ServerMessage) {
        let _ = self.tx.send(msg);
    }

    pub fn toast(&self, kind: &str, title: impl Into<String>, detail: Option<String>) {
        self.broadcast(ServerMessage::Toast(ToastPayload {
            kind: kind.to_string(),
            title: title.into(),
            detail,
        }));
    }

    pub async fn set_variables_batch(&self, updates: Vec<(String, String)>) {
        let mut changed = false;
        let snapshot = {
            let mut vars = self.variables.write().await;
            for (k, v) in updates {
                if vars.get(&k) != Some(&v) {
                    vars.insert(k, v);
                    changed = true;
                }
            }
            if changed {
                Some(vars.clone())
            } else {
                None
            }
        };
        if let Some(map) = snapshot {
            self.broadcast(ServerMessage::VariablesUpdate(map));
        }
    }

    pub async fn switch_profile(
        &self,
        profile_id: &str,
        automatic: bool,
        process_name: Option<String>,
    ) -> bool {
        let profile_name = {
            let layout = self.layout.read().await;
            match layout.profiles.iter().find(|p| p.id == profile_id) {
                Some(p) => p.name.clone(),
                None => return false,
            }
        };

        {
            let mut cur = self.active_profile_id.write().await;
            if *cur == profile_id {
                return false;
            }
            *cur = profile_id.to_string();
        }

        self.set_variables_batch(vec![
            ("profile.id".to_string(), profile_id.to_string()),
            ("profile.name".to_string(), profile_name.clone()),
        ])
        .await;

        self.broadcast(ServerMessage::ProfileSwitch(ProfileSwitchPayload {
            profile_id: profile_id.to_string(),
            profile_name: profile_name.clone(),
            automatic,
            process_name,
            pinned: self.is_profile_pinned(),
        }));

        if automatic {
            self.toast("info", format!("Profile: {}", profile_name), None);
        }
        true
    }

    pub async fn update_discord(&self, next: DiscordState) {
        let mut guard = self.discord.write().await;
        if *guard != next {
            *guard = next.clone();
            drop(guard);
            self.broadcast(ServerMessage::DiscordUpdate(next.clone()));
            self.set_variables_batch(vec![
                ("discord.connected".into(), next.connected.to_string()),
                ("discord.mute".into(), next.mute.to_string()),
                ("discord.deaf".into(), next.deaf.to_string()),
            ])
            .await;
        }
    }

    pub async fn update_media(&self, next: MediaState) {
        let mut guard = self.media.write().await;
        if *guard != next {
            *guard = next.clone();
            drop(guard);
            self.broadcast(ServerMessage::MediaUpdate(next.clone()));
            self.set_variables_batch(vec![
                ("media.title".into(), next.title),
                ("media.artist".into(), next.artist),
                ("media.status".into(), format!("{:?}", next.status)),
            ])
            .await;
        }
    }

    pub async fn update_audio(&self, next: AudioState) {
        let mut guard = self.audio.write().await;
        if *guard != next {
            *guard = next.clone();
            drop(guard);
            self.broadcast(ServerMessage::AudioUpdate(next.clone()));
            self.set_variables_batch(vec![
                ("audio.volume".into(), next.volume.to_string()),
                ("audio.muted".into(), next.muted.to_string()),
                ("audio.device".into(), next.device_name),
            ])
            .await;
        }
    }

    pub async fn update_audio_sessions(&self, next: Vec<AudioSessionInfo>) {
        let mut guard = self.audio_sessions.write().await;
        if *guard != next {
            *guard = next.clone();
            drop(guard);
            self.broadcast(ServerMessage::AudioSessionsUpdate(next));
        }
    }

    pub async fn update_audio_devices(&self, next: Vec<AudioDeviceInfo>) {
        let mut guard = self.audio_devices.write().await;
        if *guard != next {
            *guard = next.clone();
            drop(guard);
            self.broadcast(ServerMessage::AudioDevicesUpdate(next));
        }
    }

    pub async fn update_system(&self, next: SystemTelemetry) {
        {
            let mut guard = self.system.write().await;
            *guard = next.clone();
        }
        self.broadcast(ServerMessage::SystemUpdate(next.clone()));
        let mut vars = vec![
            ("sys.cpu".into(), format!("{:.1}", next.cpu)),
            ("sys.ram".into(), format!("{:.1}", next.ram_used_gb)),
            ("sys.ram_pct".into(), format!("{:.0}", next.ram_percent)),
            ("net.down".into(), format!("{:.0}", next.net_down_kbps)),
            ("net.up".into(), format!("{:.0}", next.net_up_kbps)),
        ];
        if let Some(gpu) = next.gpu_percent {
            vars.push(("sys.gpu".into(), format!("{:.0}", gpu)));
        }
        if let Some(temp) = next.gpu_temp_c {
            vars.push(("sys.gpu_temp".into(), format!("{:.0}", temp)));
        }
        if next.game.running {
            vars.push(("game.name".into(), next.game.name));
            if let Some(fps) = next.game.fps {
                vars.push(("game.fps".into(), format!("{:.0}", fps)));
            }
        }
        self.set_variables_batch(vars).await;
    }

    pub async fn update_ai_agents(&self, next: Vec<AiAgentSnapshot>) {
        let mut guard = self.ai_agents.write().await;
        if *guard != next {
            *guard = next.clone();
            drop(guard);
            self.broadcast(ServerMessage::AiUpdate(next.clone()));
            let mut vars = Vec::new();
            for agent in next {
                vars.push((
                    format!("ai.{}.status", agent.id),
                    format!("{:?}", agent.status).to_lowercase(),
                ));
                if let Some(pct) = agent.used_percent {
                    vars.push((format!("ai.{}.used_pct", agent.id), format!("{:.0}", pct)));
                }
            }
            self.set_variables_batch(vars).await;
        }
    }

    pub async fn update_weather(&self, next: WeatherState) {
        let mut guard = self.weather.write().await;
        if *guard != next {
            *guard = next.clone();
            drop(guard);
            self.broadcast(ServerMessage::WeatherUpdate(next.clone()));
            let mut vars = vec![
                ("weather.city".into(), next.city),
                ("weather.condition".into(), next.condition),
            ];
            if let Some(t) = next.temperature {
                vars.push(("weather.temp".into(), format!("{:.0}{}", t, next.temp_unit)));
            }
            self.set_variables_batch(vars).await;
        }
    }
}
