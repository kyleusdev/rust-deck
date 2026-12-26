use directories::BaseDirs;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

pub const LAYOUT_SCHEMA_VERSION: u32 = 3;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default)]
    pub pin: Option<String>,
    #[serde(default = "generate_secret")]
    pub auth_secret: String,
    #[serde(default)]
    pub discord: DiscordConfig,
    #[serde(default = "default_ai_providers")]
    pub ai_providers: Vec<AiProviderConfig>,
    #[serde(default)]
    pub weather: WeatherConfig,
    #[serde(default)]
    pub favorite_audio_devices: Vec<String>,
    #[serde(default)]
    pub custom_variables: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscordConfig {
    #[serde(default)]
    pub client_id: String,
    #[serde(default)]
    pub client_secret: String,
    #[serde(default = "default_redirect_uri")]
    pub redirect_uri: String,
    #[serde(default)]
    pub access_token: Option<String>,
    #[serde(default)]
    pub refresh_token: Option<String>,
    #[serde(default = "default_mute_fallback")]
    pub fallback_mute_keys: Vec<String>,
    #[serde(default = "default_deafen_fallback")]
    pub fallback_deafen_keys: Vec<String>,
}

impl Default for DiscordConfig {
    fn default() -> Self {
        Self {
            client_id: String::new(),
            client_secret: String::new(),
            redirect_uri: default_redirect_uri(),
            access_token: None,
            refresh_token: None,
            fallback_mute_keys: default_mute_fallback(),
            fallback_deafen_keys: default_deafen_fallback(),
        }
    }
}

impl DiscordConfig {
    pub fn is_configured(&self) -> bool {
        !self.client_id.trim().is_empty() && !self.client_secret.trim().is_empty()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiProviderConfig {
    pub id: String,
    pub name: String,
    pub kind: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub endpoint_url: Option<String>,
    #[serde(default)]
    pub headers: HashMap<String, String>,
    #[serde(default)]
    pub json_path_used: Option<String>,
    #[serde(default)]
    pub json_path_limit: Option<String>,
    #[serde(default)]
    pub json_path_status: Option<String>,
    #[serde(default)]
    pub json_path_resets_at: Option<String>,
    #[serde(default)]
    pub local_path: Option<String>,
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub process_names: Vec<String>,
    #[serde(default)]
    pub budget_limit: Option<f64>,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default = "default_ai_poll_secs")]
    pub poll_interval_seconds: u32,
}

fn default_ai_poll_secs() -> u32 {
    20
}

fn default_true() -> bool {
    true
}

pub fn default_ai_providers() -> Vec<AiProviderConfig> {
    vec![
        AiProviderConfig {
            id: "antigravity".to_string(),
            name: "Antigravity".to_string(),
            kind: "antigravity".to_string(),
            enabled: true,
            api_key: String::new(),
            endpoint_url: None,
            headers: HashMap::new(),
            json_path_used: None,
            json_path_limit: None,
            json_path_status: None,
            json_path_resets_at: None,
            local_path: None,
            command: None,
            process_names: vec!["Antigravity.exe".to_string(), "agy.exe".to_string()],
            budget_limit: None,
            unit: Some("sessions".to_string()),
            poll_interval_seconds: 10,
        },
        AiProviderConfig {
            id: "claude".to_string(),
            name: "Claude".to_string(),
            kind: "claude_code".to_string(),
            enabled: true,
            api_key: String::new(),
            endpoint_url: None,
            headers: HashMap::new(),
            json_path_used: None,
            json_path_limit: None,
            json_path_status: None,
            json_path_resets_at: None,
            local_path: None,
            command: None,
            process_names: vec!["claude.exe".to_string(), "Claude.exe".to_string()],
            budget_limit: None,
            unit: Some("req".to_string()),
            poll_interval_seconds: 20,
        },
        AiProviderConfig {
            id: "openai".to_string(),
            name: "OpenAI / Codex".to_string(),
            kind: "openai".to_string(),
            enabled: true,
            api_key: String::new(),
            endpoint_url: None,
            headers: HashMap::new(),
            json_path_used: None,
            json_path_limit: None,
            json_path_status: None,
            json_path_resets_at: None,
            local_path: None,
            command: None,
            process_names: vec!["codex.exe".to_string(), "ChatGPT.exe".to_string()],
            budget_limit: Some(100.0),
            unit: Some("USD".to_string()),
            poll_interval_seconds: 60,
        },
        AiProviderConfig {
            id: "gemini".to_string(),
            name: "Gemini CLI".to_string(),
            kind: "gemini".to_string(),
            enabled: true,
            api_key: String::new(),
            endpoint_url: None,
            headers: HashMap::new(),
            json_path_used: None,
            json_path_limit: None,
            json_path_status: None,
            json_path_resets_at: None,
            local_path: None,
            command: None,
            process_names: vec!["gemini.exe".to_string()],
            budget_limit: None,
            unit: Some("sessions".to_string()),
            poll_interval_seconds: 15,
        },
        AiProviderConfig {
            id: "opencode".to_string(),
            name: "OpenCode".to_string(),
            kind: "opencode".to_string(),
            enabled: true,
            api_key: String::new(),
            endpoint_url: None,
            headers: HashMap::new(),
            json_path_used: None,
            json_path_limit: None,
            json_path_status: None,
            json_path_resets_at: None,
            local_path: None,
            command: None,
            process_names: vec!["opencode.exe".to_string()],
            budget_limit: None,
            unit: Some("sessions".to_string()),
            poll_interval_seconds: 15,
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherConfig {
    #[serde(default)]
    pub city: String,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    #[serde(default = "default_temp_unit")]
    pub unit: String,
    #[serde(default = "default_weather_refresh")]
    pub refresh_minutes: u32,
}

impl Default for WeatherConfig {
    fn default() -> Self {
        Self {
            city: "Tokyo".to_string(),
            latitude: Some(35.6762),
            longitude: Some(139.6503),
            unit: default_temp_unit(),
            refresh_minutes: default_weather_refresh(),
        }
    }
}

fn default_temp_unit() -> String {
    "celsius".to_string()
}

fn default_weather_refresh() -> u32 {
    15
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            port: default_port(),
            pin: None,
            auth_secret: generate_secret(),
            discord: DiscordConfig::default(),
            ai_providers: default_ai_providers(),
            weather: WeatherConfig::default(),
            favorite_audio_devices: Vec::new(),
            custom_variables: HashMap::new(),
        }
    }
}

fn default_port() -> u16 {
    8787
}

fn generate_secret() -> String {
    format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
}

fn default_redirect_uri() -> String {
    "http://127.0.0.1:8787/api/discord/callback".to_string()
}

fn default_mute_fallback() -> Vec<String> {
    vec!["F13".to_string()]
}

fn default_deafen_fallback() -> Vec<String> {
    vec!["F14".to_string()]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeckLayout {
    #[serde(default = "default_layout_version")]
    pub version: u32,
    #[serde(default = "default_profile_id")]
    pub active_profile_id: String,
    pub profiles: Vec<DeckProfile>,
}

fn default_layout_version() -> u32 {
    LAYOUT_SCHEMA_VERSION
}

fn default_profile_id() -> String {
    "profile-default".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeckProfile {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default = "default_cols")]
    pub columns: u8,
    #[serde(default = "default_rows")]
    pub rows: u8,
    #[serde(default)]
    pub auto_switch_processes: Vec<String>,
    #[serde(default)]
    pub return_on_focus_loss: bool,
    pub pages: Vec<DeckPage>,
    #[serde(default)]
    pub folders: HashMap<String, DeckFolder>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeckFolder {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub parent_id: Option<String>,
    #[serde(default)]
    pub columns: Option<u8>,
    #[serde(default)]
    pub rows: Option<u8>,
    pub tiles: Vec<TileConfig>,
}

fn default_cols() -> u8 {
    5
}
fn default_rows() -> u8 {
    3
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeckPage {
    pub id: String,
    pub name: String,
    pub tiles: Vec<TileConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TileCondition {
    pub variable: String,
    #[serde(default = "default_cond_op")]
    pub operator: String,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub alert_style: bool,
    #[serde(default)]
    pub active_color: Option<String>,
}

fn default_cond_op() -> String {
    "truthy".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MacroStep {
    pub id: String,
    #[serde(default)]
    pub enabled: Option<bool>,
    #[serde(default)]
    pub delay_ms: u32,
    pub action: Box<TileActionConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TileConfig {
    pub id: String,
    pub kind: TileKind,
    pub label: String,
    #[serde(default)]
    pub sublabel: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub custom_icon: Option<String>,
    #[serde(default)]
    pub accent_color: Option<String>,
    #[serde(default)]
    pub bg_color: Option<String>,
    pub col: u8,
    pub row: u8,
    #[serde(default = "default_span")]
    pub col_span: u8,
    #[serde(default = "default_span")]
    pub row_span: u8,
    #[serde(default)]
    pub action: Option<TileActionConfig>,
    #[serde(default)]
    pub folder_id: Option<String>,
    #[serde(default)]
    pub http_poll: Option<HttpPollConfig>,
    #[serde(default)]
    pub orientation: Option<String>,
    #[serde(default)]
    pub volume_mode: Option<String>,
    #[serde(default)]
    pub target_app: Option<String>,
    #[serde(default)]
    pub telemetry_mode: Option<String>,
    #[serde(default)]
    pub ai_provider_id: Option<String>,
    #[serde(default)]
    pub clock_24h: Option<bool>,
    #[serde(default)]
    pub show_seconds: Option<bool>,
    #[serde(default)]
    pub condition: Option<TileCondition>,
}

fn default_span() -> u8 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum TileKind {
    Action,
    Folder,
    Media,
    Volume,
    System,
    AiAgent,
    Clock,
    Weather,
    Http,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum TileActionConfig {
    #[serde(rename = "DISCORD_TOGGLE_MUTE")]
    DiscordToggleMute,
    #[serde(rename = "DISCORD_TOGGLE_DEAFEN")]
    DiscordToggleDeafen,
    #[serde(rename = "AUDIO_TOGGLE_MUTE")]
    AudioToggleMute,
    #[serde(rename = "AUDIO_SWITCH_DEVICE")]
    AudioSwitchDevice {
        #[serde(default, rename = "deviceId")]
        device_id: Option<String>,
        #[serde(default)]
        cycle: bool,
    },
    #[serde(rename = "MEDIA_PLAY_PAUSE")]
    MediaPlayPause,
    #[serde(rename = "MEDIA_NEXT")]
    MediaNext,
    #[serde(rename = "MEDIA_PREVIOUS")]
    MediaPrevious,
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
        #[serde(default = "default_ide_name")]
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
        #[serde(default = "default_shell")]
        shell: String,
        script: String,
    },
    #[serde(rename = "SWITCH_PROFILE")]
    SwitchProfile {
        #[serde(rename = "profileId")]
        profile_id: String,
    },
    #[serde(rename = "SET_VARIABLE")]
    SetVariable { name: String, value: String },
    #[serde(rename = "MULTI_ACTION")]
    MultiAction { steps: Vec<MacroStep> },
    #[serde(rename = "WEBHOOK")]
    Webhook {
        url: String,
        #[serde(default = "default_webhook_method")]
        method: String,
        #[serde(default)]
        headers: HashMap<String, String>,
        #[serde(default)]
        body: Option<String>,
    },
}

fn default_webhook_method() -> String {
    "POST".to_string()
}

fn default_ide_name() -> String {
    "antigravity".to_string()
}

fn default_shell() -> String {
    "powershell".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HttpPollConfig {
    pub url: String,
    #[serde(default = "default_poll_method")]
    pub method: String,
    #[serde(default)]
    pub headers: HashMap<String, String>,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default = "default_poll_interval")]
    pub interval_seconds: u32,
    #[serde(default)]
    pub json_path: Option<String>,
    #[serde(default)]
    pub prefix: Option<String>,
    #[serde(default)]
    pub unit: Option<String>,
}

fn default_poll_method() -> String {
    "GET".to_string()
}

fn default_poll_interval() -> u32 {
    30
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyLayoutV1 {
    #[serde(default = "default_cols")]
    columns: u8,
    #[serde(default = "default_rows")]
    rows: u8,
    pages: Vec<DeckPage>,
}

pub fn config_dir() -> PathBuf {
    let dir = BaseDirs::new()
        .map(|b| b.config_dir().join("DeckDaemon"))
        .unwrap_or_else(|| PathBuf::from("./DeckDaemon"));
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn icons_dir() -> PathBuf {
    let dir = config_dir().join("icons");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

pub fn layout_path() -> PathBuf {
    config_dir().join("layout.json")
}

pub fn load_config() -> AppConfig {
    let path = config_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&raw) {
            let mut changed = false;
            if cfg.auth_secret.trim().is_empty() {
                cfg.auth_secret = generate_secret();
                changed = true;
            }
            if cfg.ai_providers.is_empty() {
                cfg.ai_providers = default_ai_providers();
                changed = true;
            }
            if changed {
                let _ = save_config(&cfg);
            }
            return cfg;
        }
    }
    let cfg = AppConfig::default();
    let _ = save_config(&cfg);
    cfg
}

pub fn save_config(cfg: &AppConfig) -> std::io::Result<()> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    fs::write(path, json)
}

pub fn load_layout() -> DeckLayout {
    let path = layout_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(mut layout) = serde_json::from_str::<DeckLayout>(&raw) {
            if !layout.profiles.is_empty() {
                if !layout.profiles.iter().any(|p| p.id == layout.active_profile_id) {
                    layout.active_profile_id = layout.profiles[0].id.clone();
                }
                layout.version = LAYOUT_SCHEMA_VERSION;
                return layout;
            }
        }
        if let Ok(legacy) = serde_json::from_str::<LegacyLayoutV1>(&raw) {
            if !legacy.pages.is_empty() {
                let mut v3 = default_layout();
                if let Some(first) = v3.profiles.first_mut() {
                    first.columns = legacy.columns.clamp(2, 8);
                    first.rows = legacy.rows.clamp(2, 6);
                    first.pages = legacy.pages;
                }
                let _ = save_layout(&v3);
                tracing::info!("Migrated legacy v1 layout.json cleanly into DeckDaemon v3.0");
                return v3;
            }
        }
    }
    let layout = default_layout();
    let _ = save_layout(&layout);
    layout
}

pub fn save_layout(layout: &DeckLayout) -> std::io::Result<()> {
    let path = layout_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(layout)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    fs::write(path, json)
}

pub fn compute_session_token(pin: &str, secret: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(secret.as_bytes());
    hasher.update(b":deckdaemon-pin:");
    hasher.update(pin.as_bytes());
    let digest = hasher.finalize();
    digest.iter().map(|b| format!("{:02x}", b)).collect()
}

pub fn constant_time_eq(a: &str, b: &str) -> bool {
    let a = a.as_bytes();
    let b = b.as_bytes();
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn tile_base(id: &str, kind: TileKind, label: &str, col: u8, row: u8) -> TileConfig {
    TileConfig {
        id: id.to_string(),
        kind,
        label: label.to_string(),
        sublabel: None,
        icon: None,
        custom_icon: None,
        accent_color: None,
        bg_color: None,
        col,
        row,
        col_span: 1,
        row_span: 1,
        action: None,
        folder_id: None,
        http_poll: None,
        orientation: None,
        volume_mode: None,
        target_app: None,
        telemetry_mode: None,
        ai_provider_id: None,
        clock_24h: None,
        show_seconds: None,
        condition: None,
    }
}

pub fn default_layout() -> DeckLayout {
    let audio_folder_tiles = vec![
        {
            let mut t = tile_base("fld-audio-master", TileKind::Volume, "Master", 1, 0);
            t.row_span = 2;
            t.orientation = Some("vertical".into());
            t.volume_mode = Some("master".into());
            t
        },
        {
            let mut t = tile_base("fld-audio-focused", TileKind::Volume, "Focused App", 2, 0);
            t.row_span = 2;
            t.orientation = Some("vertical".into());
            t.volume_mode = Some("focused".into());
            t
        },
        {
            let mut t = tile_base("fld-audio-discord", TileKind::Volume, "Discord", 3, 0);
            t.row_span = 2;
            t.orientation = Some("vertical".into());
            t.volume_mode = Some("app".into());
            t.target_app = Some("Discord.exe".into());
            t
        },
        {
            let mut t = tile_base("fld-audio-browser", TileKind::Volume, "Browser", 4, 0);
            t.row_span = 2;
            t.orientation = Some("vertical".into());
            t.volume_mode = Some("app".into());
            t.target_app = Some("chrome.exe".into());
            t
        },
        {
            let mut t = tile_base("fld-audio-switch", TileKind::Action, "Switch Output", 0, 1);
            t.sublabel = Some("{audio.device}".into());
            t.icon = Some("speaker".into());
            t.action = Some(TileActionConfig::AudioSwitchDevice {
                device_id: None,
                cycle: true,
            });
            t
        },
        {
            let mut t = tile_base("fld-audio-mute", TileKind::Action, "Mute PC", 0, 2);
            t.icon = Some("volume-x".into());
            t.action = Some(TileActionConfig::AudioToggleMute);
            t
        },
    ];

    let mut default_folders = HashMap::new();
    default_folders.insert(
        "folder-audio".to_string(),
        DeckFolder {
            id: "folder-audio".to_string(),
            name: "Audio Mixer".to_string(),
            parent_id: None,
            columns: Some(5),
            rows: Some(3),
            tiles: audio_folder_tiles,
        },
    );

    let default_profile = DeckProfile {
        id: "profile-default".to_string(),
        name: "Desk".to_string(),
        icon: Some("layout-grid".into()),
        columns: 5,
        rows: 3,
        auto_switch_processes: vec![],
        return_on_focus_loss: false,
        folders: default_folders,
        pages: vec![
            DeckPage {
                id: "page-main".to_string(),
                name: "Control".to_string(),
                tiles: vec![
                    {
                        let mut t = tile_base("tile-discord-mute", TileKind::Action, "Mic", 0, 0);
                        t.sublabel = Some("Discord".into());
                        t.icon = Some("mic".into());
                        t.action = Some(TileActionConfig::DiscordToggleMute);
                        t
                    },
                    {
                        let mut t = tile_base("tile-discord-deafen", TileKind::Action, "Deafen", 1, 0);
                        t.sublabel = Some("Discord".into());
                        t.icon = Some("headphones".into());
                        t.action = Some(TileActionConfig::DiscordToggleDeafen);
                        t
                    },
                    {
                        let mut t = tile_base("tile-media", TileKind::Media, "Now Playing", 2, 0);
                        t.col_span = 2;
                        t.icon = Some("music".into());
                        t
                    },
                    {
                        let mut t = tile_base("tile-volume", TileKind::Volume, "Master", 4, 0);
                        t.row_span = 2;
                        t.orientation = Some("vertical".into());
                        t.volume_mode = Some("master".into());
                        t
                    },
                    {
                        let mut t = tile_base("tile-folder-audio", TileKind::Folder, "Mixer", 0, 1);
                        t.sublabel = Some("Per-App".into());
                        t.icon = Some("sliders".into());
                        t.folder_id = Some("folder-audio".into());
                        t
                    },
                    {
                        let mut t = tile_base("tile-switch-output", TileKind::Action, "Output", 1, 1);
                        t.sublabel = Some("{audio.device}".into());
                        t.icon = Some("speaker".into());
                        t.action = Some(TileActionConfig::AudioSwitchDevice {
                            device_id: None,
                            cycle: true,
                        });
                        t
                    },
                    {
                        let mut t = tile_base("tile-system", TileKind::System, "System", 2, 1);
                        t.col_span = 2;
                        t.telemetry_mode = Some("system".into());
                        t
                    },
                    {
                        let mut t = tile_base("tile-dev-profile", TileKind::Action, "Dev / AI", 0, 2);
                        t.sublabel = Some("Profile".into());
                        t.icon = Some("bot".into());
                        t.action = Some(TileActionConfig::SwitchProfile {
                            profile_id: "profile-dev".into(),
                        });
                        t
                    },
                    {
                        let mut t = tile_base("tile-gaming-profile", TileKind::Action, "Gaming", 1, 2);
                        t.sublabel = Some("Profile".into());
                        t.icon = Some("gamepad-2".into());
                        t.action = Some(TileActionConfig::SwitchProfile {
                            profile_id: "profile-gaming".into(),
                        });
                        t
                    },
                    {
                        let mut t = tile_base("tile-clock", TileKind::Clock, "Clock", 2, 2);
                        t.clock_24h = Some(true);
                        t.show_seconds = Some(false);
                        t
                    },
                    tile_base("tile-weather", TileKind::Weather, "Weather", 3, 2),
                    {
                        let mut t = tile_base("tile-audio-mute", TileKind::Action, "Mute PC", 4, 2);
                        t.icon = Some("volume-x".into());
                        t.action = Some(TileActionConfig::AudioToggleMute);
                        t
                    },
                ],
            },
            DeckPage {
                id: "page-utils".to_string(),
                name: "Utilities".to_string(),
                tiles: vec![
                    {
                        let mut t = tile_base("tile-media-xl", TileKind::Media, "Now Playing", 0, 0);
                        t.col_span = 2;
                        t.row_span = 2;
                        t
                    },
                    {
                        let mut t = tile_base("tile-terminal", TileKind::Action, "Terminal", 2, 0);
                        t.sublabel = Some("wt.exe".into());
                        t.icon = Some("terminal".into());
                        t.action = Some(TileActionConfig::Launch {
                            path: "wt.exe".into(),
                            args: vec![],
                        });
                        t
                    },
                    {
                        let mut t = tile_base("tile-capture", TileKind::Action, "Capture", 3, 0);
                        t.sublabel = Some("Win+Shift+S".into());
                        t.icon = Some("camera".into());
                        t.action = Some(TileActionConfig::Hotkey {
                            keys: vec!["Win".into(), "Shift".into(), "S".into()],
                        });
                        t
                    },
                    {
                        let mut t = tile_base("tile-tasks", TileKind::Action, "Tasks", 4, 0);
                        t.sublabel = Some("Ctrl+Shift+Esc".into());
                        t.icon = Some("activity".into());
                        t.action = Some(TileActionConfig::Hotkey {
                            keys: vec!["Ctrl".into(), "Shift".into(), "Escape".into()],
                        });
                        t
                    },
                    {
                        let mut t = tile_base("tile-http-health", TileKind::Http, "Host API", 2, 1);
                        t.col_span = 2;
                        t.sublabel = Some("HTTP Poller".into());
                        t.icon = Some("webhook".into());
                        t.action = Some(TileActionConfig::Webhook {
                            url: "http://127.0.0.1:8787/api/health".into(),
                            method: "GET".into(),
                            headers: HashMap::new(),
                            body: None,
                        });
                        t.http_poll = Some(HttpPollConfig {
                            url: "http://127.0.0.1:8787/api/health".into(),
                            method: "GET".into(),
                            headers: HashMap::new(),
                            body: None,
                            interval_seconds: 30,
                            json_path: Some("status".into()),
                            prefix: None,
                            unit: None,
                        });
                        t
                    },
                    {
                        let mut t = tile_base("tile-explorer", TileKind::Action, "Explorer", 4, 1);
                        t.icon = Some("folder".into());
                        t.action = Some(TileActionConfig::Launch {
                            path: "explorer.exe".into(),
                            args: vec![],
                        });
                        t
                    },
                    {
                        let mut t = tile_base("tile-vol-focused", TileKind::Volume, "Focused App", 0, 2);
                        t.col_span = 2;
                        t.orientation = Some("horizontal".into());
                        t.volume_mode = Some("focused".into());
                        t
                    },
                    {
                        let mut t = tile_base("tile-script-dns", TileKind::Action, "Flush DNS", 2, 2);
                        t.sublabel = Some("PowerShell".into());
                        t.icon = Some("zap".into());
                        t.action = Some(TileActionConfig::RunScript {
                            shell: "powershell".into(),
                            script: "Clear-DnsClientCache; Write-Output 'DNS cache cleared'".into(),
                        });
                        t
                    },
                    {
                        let mut t = tile_base("tile-f13", TileKind::Action, "Macro F13", 3, 2);
                        t.sublabel = Some("F13".into());
                        t.icon = Some("radio".into());
                        t.action = Some(TileActionConfig::Hotkey {
                            keys: vec!["F13".into()],
                        });
                        t
                    },
                    {
                        let mut t = tile_base("tile-f14", TileKind::Action, "Clip F14", 4, 2);
                        t.sublabel = Some("F14".into());
                        t.icon = Some("clapperboard".into());
                        t.action = Some(TileActionConfig::Hotkey {
                            keys: vec!["F14".into()],
                        });
                        t
                    },
                ],
            },
        ],
    };

    let dev_profile = DeckProfile {
        id: "profile-dev".to_string(),
        name: "Dev / AI".to_string(),
        icon: Some("bot".into()),
        columns: 5,
        rows: 3,
        auto_switch_processes: vec![
            "Antigravity.exe".to_string(),
            "Code.exe".to_string(),
            "WindowsTerminal.exe".to_string(),
            "Cursor.exe".to_string(),
        ],
        return_on_focus_loss: false,
        folders: HashMap::new(),
        pages: vec![DeckPage {
            id: "page-dev-main".to_string(),
            name: "AI Studio".to_string(),
            tiles: vec![
                {
                    let mut t = tile_base("dev-ai-agy", TileKind::AiAgent, "Antigravity", 0, 0);
                    t.col_span = 2;
                    t.ai_provider_id = Some("antigravity".into());
                    t
                },
                {
                    let mut t = tile_base("dev-ai-claude", TileKind::AiAgent, "Claude", 2, 0);
                    t.ai_provider_id = Some("claude".into());
                    t
                },
                {
                    let mut t = tile_base("dev-ai-openai", TileKind::AiAgent, "OpenAI", 3, 0);
                    t.ai_provider_id = Some("openai".into());
                    t
                },
                {
                    let mut t = tile_base("dev-back-desk", TileKind::Action, "Desk", 4, 0);
                    t.sublabel = Some("Profile".into());
                    t.icon = Some("home".into());
                    t.action = Some(TileActionConfig::SwitchProfile {
                        profile_id: "profile-default".into(),
                    });
                    t
                },
                {
                    let mut t = tile_base("dev-prompt-fix", TileKind::Action, "Fix Errors", 0, 1);
                    t.sublabel = Some("AI Prompt".into());
                    t.icon = Some("sparkles".into());
                    t.action = Some(TileActionConfig::AiPrompt {
                        text: "Fix all compiler and type errors cleanly with minimal changes."
                            .into(),
                        auto_submit: true,
                        restore_clipboard: true,
                    });
                    t
                },
                {
                    let mut t = tile_base("dev-prompt-commit", TileKind::Action, "Commit Msg", 1, 1);
                    t.sublabel = Some("AI Prompt".into());
                    t.icon = Some("git-commit-horizontal".into());
                    t.action = Some(TileActionConfig::AiPrompt {
                        text: "Write a concise conventional commit message summarizing this diff."
                            .into(),
                        auto_submit: true,
                        restore_clipboard: true,
                    });
                    t
                },
                {
                    let mut t = tile_base("dev-prompt-review", TileKind::Action, "Audit Diff", 2, 1);
                    t.sublabel = Some("AI Prompt".into());
                    t.icon = Some("shield".into());
                    t.action = Some(TileActionConfig::AiPrompt {
                        text: "Review this change for bugs, edge cases, and unnecessary complexity."
                            .into(),
                        auto_submit: true,
                        restore_clipboard: true,
                    });
                    t
                },
                {
                    let mut t = tile_base("dev-sys", TileKind::System, "Build Load", 3, 1);
                    t.col_span = 2;
                    t.telemetry_mode = Some("system".into());
                    t
                },
                {
                    let mut t = tile_base("dev-open-term", TileKind::Action, "Terminal", 0, 2);
                    t.sublabel = Some("Workspace".into());
                    t.icon = Some("terminal".into());
                    t.action = Some(TileActionConfig::Launch {
                        path: "wt.exe".into(),
                        args: vec![],
                    });
                    t
                },
                {
                    let mut t = tile_base("dev-github", TileKind::Action, "GitHub", 1, 2);
                    t.sublabel = Some("URL".into());
                    t.icon = Some("globe".into());
                    t.action = Some(TileActionConfig::OpenUrl {
                        url: "https://github.com".into(),
                    });
                    t
                },
                {
                    let mut t = tile_base("dev-localhost", TileKind::Action, "Localhost", 2, 2);
                    t.sublabel = Some(":5173".into());
                    t.icon = Some("code".into());
                    t.action = Some(TileActionConfig::OpenUrl {
                        url: "http://localhost:5173".into(),
                    });
                    t
                },
                {
                    let mut t = tile_base("dev-media", TileKind::Media, "Focus Music", 3, 2);
                    t.col_span = 2;
                    t
                },
            ],
        }],
    };

    let gaming_profile = DeckProfile {
        id: "profile-gaming".to_string(),
        name: "Gaming".to_string(),
        icon: Some("gamepad-2".into()),
        columns: 5,
        rows: 3,
        auto_switch_processes: vec![
            "cs2.exe".to_string(),
            "FortniteClient-Win64-Shipping.exe".to_string(),
            "VALORANT-Win64-Shipping.exe".to_string(),
            "eldenring.exe".to_string(),
            "Cyberpunk2077.exe".to_string(),
        ],
        return_on_focus_loss: false,
        folders: HashMap::new(),
        pages: vec![DeckPage {
            id: "page-game-main".to_string(),
            name: "HUD".to_string(),
            tiles: vec![
                {
                    let mut t = tile_base("game-perf", TileKind::System, "Game Perf", 0, 0);
                    t.col_span = 2;
                    t.row_span = 2;
                    t.telemetry_mode = Some("game".into());
                    t
                },
                {
                    let mut t = tile_base("game-mic", TileKind::Action, "Mic", 2, 0);
                    t.sublabel = Some("Discord".into());
                    t.icon = Some("mic".into());
                    t.action = Some(TileActionConfig::DiscordToggleMute);
                    t
                },
                {
                    let mut t = tile_base("game-deaf", TileKind::Action, "Deafen", 3, 0);
                    t.sublabel = Some("Discord".into());
                    t.icon = Some("headphones".into());
                    t.action = Some(TileActionConfig::DiscordToggleDeafen);
                    t
                },
                {
                    let mut t = tile_base("game-vol-focused", TileKind::Volume, "Game Vol", 4, 0);
                    t.row_span = 2;
                    t.orientation = Some("vertical".into());
                    t.volume_mode = Some("focused".into());
                    t
                },
                {
                    let mut t = tile_base("game-clip", TileKind::Action, "Save Clip", 2, 1);
                    t.sublabel = Some("Alt+F10".into());
                    t.icon = Some("clapperboard".into());
                    t.action = Some(TileActionConfig::Hotkey {
                        keys: vec!["Alt".into(), "F10".into()],
                    });
                    t
                },
                {
                    let mut t = tile_base("game-output", TileKind::Action, "Output", 3, 1);
                    t.sublabel = Some("{audio.device}".into());
                    t.icon = Some("speaker".into());
                    t.action = Some(TileActionConfig::AudioSwitchDevice {
                        device_id: None,
                        cycle: true,
                    });
                    t
                },
                {
                    let mut t = tile_base("game-media", TileKind::Media, "Now Playing", 0, 2);
                    t.col_span = 2;
                    t
                },
                {
                    let mut t = tile_base("game-vol-discord", TileKind::Volume, "Discord", 2, 2);
                    t.col_span = 2;
                    t.orientation = Some("horizontal".into());
                    t.volume_mode = Some("app".into());
                    t.target_app = Some("Discord.exe".into());
                    t
                },
                {
                    let mut t = tile_base("game-home", TileKind::Action, "Desk", 4, 2);
                    t.sublabel = Some("Profile".into());
                    t.icon = Some("home".into());
                    t.action = Some(TileActionConfig::SwitchProfile {
                        profile_id: "profile-default".into(),
                    });
                    t
                },
            ],
        }],
    };

    DeckLayout {
        version: LAYOUT_SCHEMA_VERSION,
        active_profile_id: "profile-default".to_string(),
        profiles: vec![default_profile, dev_profile, gaming_profile],
    }
}

pub fn is_autostart_enabled() -> bool {
    use windows::core::w;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ,
    };

    unsafe {
        let mut hkey = HKEY::default();
        let status = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"),
            0,
            KEY_READ,
            &mut hkey,
        );
        if status.is_err() {
            return false;
        }
        let mut size = 0u32;
        let query = RegQueryValueExW(hkey, w!("DeckDaemon"), None, None, None, Some(&mut size));
        let _ = RegCloseKey(hkey);
        query.is_ok() && size > 0
    }
}

pub fn set_autostart_enabled(enabled: bool) -> Result<(), String> {
    use windows::core::w;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
        KEY_SET_VALUE, REG_SZ,
    };

    unsafe {
        let mut hkey = HKEY::default();
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        )
        .ok()
        .map_err(|e| format!("Failed to open Run registry key: {}", e))?;

        let result = if enabled {
            let exe = std::env::current_exe()
                .map_err(|e| format!("Failed to determine executable path: {}", e))?;
            let value = format!("\"{}\"", exe.display());
            let wide: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
            let bytes: &[u8] =
                std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2);
            RegSetValueExW(hkey, w!("DeckDaemon"), 0, REG_SZ, Some(bytes))
                .ok()
                .map_err(|e| format!("Failed to write startup value: {}", e))
        } else {
            let _ = RegDeleteValueW(hkey, w!("DeckDaemon"));
            Ok(())
        };

        let _ = RegCloseKey(hkey);
        result
    }
}
