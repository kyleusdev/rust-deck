use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::config::{DeckLayout, MacroStep};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum ServerMessage {
    #[serde(rename = "FULL_STATE")]
    FullState(FullStatePayload),
    #[serde(rename = "DISCORD_UPDATE")]
    DiscordUpdate(DiscordState),
    #[serde(rename = "MEDIA_UPDATE")]
    MediaUpdate(MediaState),
    #[serde(rename = "AUDIO_UPDATE")]
    AudioUpdate(AudioState),
    #[serde(rename = "AUDIO_SESSIONS_UPDATE")]
    AudioSessionsUpdate(Vec<AudioSessionInfo>),
    #[serde(rename = "AUDIO_DEVICES_UPDATE")]
    AudioDevicesUpdate(Vec<AudioDeviceInfo>),
    #[serde(rename = "SYSTEM_UPDATE")]
    SystemUpdate(SystemTelemetry),
    #[serde(rename = "AI_UPDATE")]
    AiUpdate(Vec<AiAgentSnapshot>),
    #[serde(rename = "WEATHER_UPDATE")]
    WeatherUpdate(WeatherState),
    #[serde(rename = "VARIABLES_UPDATE")]
    VariablesUpdate(HashMap<String, String>),
    #[serde(rename = "LAYOUT_UPDATE")]
    LayoutUpdate(DeckLayout),
    #[serde(rename = "PROFILE_SWITCH")]
    ProfileSwitch(ProfileSwitchPayload),
    #[serde(rename = "TOAST")]
    Toast(ToastPayload),
    #[serde(rename = "ACTION_RESULT")]
    ActionResult(ActionResultPayload),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FullStatePayload {
    pub layout: DeckLayout,
    pub active_profile_id: String,
    pub profile_pinned: bool,
    pub focused_process: String,
    pub discord: DiscordState,
    pub media: MediaState,
    pub audio: AudioState,
    pub audio_sessions: Vec<AudioSessionInfo>,
    pub audio_devices: Vec<AudioDeviceInfo>,
    pub system: SystemTelemetry,
    pub ai_agents: Vec<AiAgentSnapshot>,
    pub weather: WeatherState,
    pub variables: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DiscordState {
    pub connected: bool,
    pub configured: bool,
    pub authenticated: bool,
    pub mute: bool,
    pub deaf: bool,
    pub status_message: Option<String>,
}

impl Default for DiscordState {
    fn default() -> Self {
        Self {
            connected: false,
            configured: false,
            authenticated: false,
            mute: false,
            deaf: false,
            status_message: Some("RPC not configured".to_string()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MediaState {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub status: PlaybackStatus,
    pub app_id: String,
    pub cover_hash: Option<String>,
}

impl Default for MediaState {
    fn default() -> Self {
        Self {
            title: String::new(),
            artist: String::new(),
            album: String::new(),
            status: PlaybackStatus::Stopped,
            app_id: String::new(),
            cover_hash: None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum PlaybackStatus {
    Playing,
    Paused,
    Stopped,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AudioState {
    pub volume: u8,
    pub muted: bool,
    pub device_name: String,
    pub device_id: String,
}

impl Default for AudioState {
    fn default() -> Self {
        Self {
            volume: 50,
            muted: false,
            device_name: "Default Audio".to_string(),
            device_id: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AudioSessionInfo {
    pub pid: u32,
    pub process_name: String,
    pub display_name: String,
    pub volume: u8,
    pub muted: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AudioDeviceInfo {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GameTelemetry {
    pub running: bool,
    pub name: String,
    pub process_name: String,
    pub fps: Option<f32>,
    pub frame_time_ms: Option<f32>,
    pub gpu_percent: Option<f32>,
    pub vram_mb: Option<u32>,
    pub ram_mb: Option<u32>,
    pub session_seconds: u64,
}

impl Default for GameTelemetry {
    fn default() -> Self {
        Self {
            running: false,
            name: String::new(),
            process_name: String::new(),
            fps: None,
            frame_time_ms: None,
            gpu_percent: None,
            vram_mb: None,
            ram_mb: None,
            session_seconds: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SystemTelemetry {
    pub cpu: f32,
    pub ram_used_gb: f32,
    pub ram_total_gb: f32,
    pub ram_percent: f32,
    pub gpu_percent: Option<f32>,
    pub gpu_temp_c: Option<f32>,
    pub vram_used_mb: Option<u32>,
    pub vram_total_mb: Option<u32>,
    pub gpu_name: Option<String>,
    pub net_down_kbps: f32,
    pub net_up_kbps: f32,
    pub focused_process: String,
    pub game: GameTelemetry,
}

impl Default for SystemTelemetry {
    fn default() -> Self {
        Self {
            cpu: 0.0,
            ram_used_gb: 0.0,
            ram_total_gb: 0.0,
            ram_percent: 0.0,
            gpu_percent: None,
            gpu_temp_c: None,
            vram_used_mb: None,
            vram_total_mb: None,
            gpu_name: None,
            net_down_kbps: 0.0,
            net_up_kbps: 0.0,
            focused_process: String::new(),
            game: GameTelemetry::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AiAgentStatus {
    Idle,
    Running,
    Waiting,
    RateLimited,
    Offline,
    Unconfigured,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AiAgentSnapshot {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub status: AiAgentStatus,
    pub activity: Option<String>,
    pub model: Option<String>,
    pub used: Option<f64>,
    pub limit: Option<f64>,
    pub remaining: Option<f64>,
    pub used_percent: Option<f64>,
    pub unit: Option<String>,
    pub resets_at: Option<String>,
    pub session_count: Option<u32>,
    pub updated_at: String,
    pub stale: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WeatherState {
    pub configured: bool,
    pub city: String,
    pub temperature: Option<f32>,
    pub apparent_temperature: Option<f32>,
    pub high: Option<f32>,
    pub low: Option<f32>,
    pub humidity: Option<u8>,
    pub wind_speed: Option<f32>,
    pub wind_unit: String,
    pub temp_unit: String,
    pub weather_code: Option<u16>,
    pub condition: String,
    pub is_day: bool,
    pub updated_at: Option<String>,
}

impl Default for WeatherState {
    fn default() -> Self {
        Self {
            configured: false,
            city: String::new(),
            temperature: None,
            apparent_temperature: None,
            high: None,
            low: None,
            humidity: None,
            wind_speed: None,
            wind_unit: "km/h".to_string(),
            temp_unit: "°C".to_string(),
            weather_code: None,
            condition: "Not configured".to_string(),
            is_day: true,
            updated_at: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileSwitchPayload {
    pub profile_id: String,
    pub profile_name: String,
    pub automatic: bool,
    pub process_name: Option<String>,
    pub pinned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToastPayload {
    pub kind: String,
    pub title: String,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionResultPayload {
    pub tile_id: Option<String>,
    pub ok: bool,
    pub message: Option<String>,
    pub status_code: Option<u16>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum ClientMessage {
    #[serde(rename = "ACTION")]
    Action(ClientAction),
    #[serde(rename = "SET_PROFILE_PIN")]
    SetProfilePin { pinned: bool },
    #[serde(rename = "SWITCH_PROFILE")]
    SwitchProfile {
        #[serde(rename = "profileId")]
        profile_id: String,
    },
    #[serde(rename = "PING")]
    Ping,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum ClientAction {
    #[serde(rename = "DISCORD_TOGGLE_MUTE")]
    DiscordToggleMute,
    #[serde(rename = "DISCORD_TOGGLE_DEAFEN")]
    DiscordToggleDeafen,
    #[serde(rename = "MEDIA_PLAY_PAUSE")]
    MediaPlayPause,
    #[serde(rename = "MEDIA_NEXT")]
    MediaNext,
    #[serde(rename = "MEDIA_PREVIOUS")]
    MediaPrevious,
    #[serde(rename = "AUDIO_SET_VOLUME")]
    AudioSetVolume { value: u8 },
    #[serde(rename = "AUDIO_TOGGLE_MUTE")]
    AudioToggleMute,
    #[serde(rename = "AUDIO_SET_APP_VOLUME")]
    AudioSetAppVolume {
        #[serde(rename = "processName")]
        process_name: String,
        value: u8,
    },
    #[serde(rename = "AUDIO_TOGGLE_APP_MUTE")]
    AudioToggleAppMute {
        #[serde(rename = "processName")]
        process_name: String,
    },
    #[serde(rename = "AUDIO_SET_FOCUSED_VOLUME")]
    AudioSetFocusedVolume { value: u8 },
    #[serde(rename = "AUDIO_TOGGLE_FOCUSED_MUTE")]
    AudioToggleFocusedMute,
    #[serde(rename = "AUDIO_SWITCH_DEVICE")]
    AudioSwitchDevice {
        #[serde(default, rename = "deviceId")]
        device_id: Option<String>,
        #[serde(default)]
        cycle: bool,
    },
    #[serde(rename = "HOTKEY")]
    Hotkey { keys: Vec<String> },
    #[serde(rename = "LAUNCH")]
    Launch {
        path: String,
        #[serde(default)]
        args: Vec<String>,
    },
    #[serde(rename = "OPEN_URL")]
    OpenUrl { url: String },
    #[serde(rename = "OPEN_WORKSPACE")]
    OpenWorkspace {
        path: String,
        #[serde(default = "default_ide")]
        ide: String,
    },
    #[serde(rename = "AI_PROMPT")]
    AiPrompt {
        text: String,
        #[serde(default, rename = "autoSubmit")]
        auto_submit: bool,
        #[serde(default = "default_true", rename = "restoreClipboard")]
        restore_clipboard: bool,
    },
    #[serde(rename = "RUN_SCRIPT")]
    RunScript {
        shell: String,
        script: String,
        #[serde(default, rename = "tileId")]
        tile_id: Option<String>,
    },
    #[serde(rename = "SWITCH_PROFILE")]
    SwitchProfile {
        #[serde(rename = "profileId")]
        profile_id: String,
    },
    #[serde(rename = "SET_VARIABLE")]
    SetVariable { name: String, value: String },
    #[serde(rename = "MULTI_ACTION")]
    MultiAction {
        steps: Vec<MacroStep>,
        #[serde(default, rename = "tileId")]
        tile_id: Option<String>,
    },
    #[serde(rename = "WEBHOOK")]
    Webhook {
        url: String,
        #[serde(default = "default_http_method")]
        method: String,
        #[serde(default)]
        headers: HashMap<String, String>,
        #[serde(default)]
        body: Option<String>,
        #[serde(default, rename = "tileId")]
        tile_id: Option<String>,
    },
}

fn default_http_method() -> String {
    "POST".to_string()
}

fn default_ide() -> String {
    "antigravity".to_string()
}

fn default_true() -> bool {
    true
}
