export type TileKind =
  | 'action'
  | 'folder'
  | 'media'
  | 'volume'
  | 'system'
  | 'aiAgent'
  | 'clock'
  | 'weather'
  | 'http';

export type PlaybackStatus = 'Playing' | 'Paused' | 'Stopped';

export interface DiscordState {
  connected: boolean;
  configured: boolean;
  authenticated: boolean;
  mute: boolean;
  deaf: boolean;
  statusMessage?: string | null;
}

export interface MediaState {
  title: string;
  artist: string;
  album: string;
  status: PlaybackStatus;
  appId: string;
  coverHash?: string | null;
}

export interface AudioState {
  volume: number;
  muted: boolean;
  deviceName: string;
  deviceId: string;
}

export interface AudioSessionInfo {
  pid: number;
  processName: string;
  displayName: string;
  volume: number;
  muted: boolean;
  active: boolean;
}

export interface AudioDeviceInfo {
  id: string;
  name: string;
  isDefault: boolean;
}

export interface GameTelemetry {
  running: boolean;
  name: string;
  processName: string;
  fps?: number | null;
  frameTimeMs?: number | null;
  gpuPercent?: number | null;
  vramMb?: number | null;
  ramMb?: number | null;
  sessionSeconds: number;
}

export interface SystemTelemetry {
  cpu: number;
  ramUsedGb: number;
  ramTotalGb: number;
  ramPercent: number;
  gpuPercent?: number | null;
  gpuTempC?: number | null;
  vramUsedMb?: number | null;
  vramTotalMb?: number | null;
  gpuName?: string | null;
  netDownKbps: number;
  netUpKbps: number;
  focusedProcess: string;
  game: GameTelemetry;
}

export type AiAgentStatus =
  | 'idle'
  | 'running'
  | 'waiting'
  | 'rate_limited'
  | 'offline'
  | 'unconfigured';

export interface AiAgentSnapshot {
  id: string;
  name: string;
  kind: string;
  status: AiAgentStatus;
  activity?: string | null;
  model?: string | null;
  used?: number | null;
  limit?: number | null;
  remaining?: number | null;
  usedPercent?: number | null;
  unit?: string | null;
  resetsAt?: string | null;
  sessionCount?: number | null;
  updatedAt: string;
  stale: boolean;
  error?: string | null;
}

export interface WeatherState {
  configured: boolean;
  city: string;
  temperature?: number | null;
  apparentTemperature?: number | null;
  high?: number | null;
  low?: number | null;
  humidity?: number | null;
  windSpeed?: number | null;
  windUnit: string;
  tempUnit: string;
  weatherCode?: number | null;
  condition: string;
  isDay: boolean;
  updatedAt?: string | null;
}

export interface TileCondition {
  variable: string;
  operator: 'truthy' | 'eq' | 'neq' | 'gt' | 'lt' | 'contains' | string;
  value: string;
  alertStyle: boolean;
  activeColor?: string | null;
}

export interface MacroStep {
  id: string;
  enabled?: boolean;
  delayMs: number;
  action: TileActionConfig;
}

export type TileActionConfig =
  | { kind: 'DISCORD_TOGGLE_MUTE' }
  | { kind: 'DISCORD_TOGGLE_DEAFEN' }
  | { kind: 'AUDIO_TOGGLE_MUTE' }
  | { kind: 'AUDIO_SWITCH_DEVICE'; deviceId?: string | null; cycle?: boolean }
  | { kind: 'MEDIA_PLAY_PAUSE' }
  | { kind: 'MEDIA_NEXT' }
  | { kind: 'MEDIA_PREVIOUS' }
  | { kind: 'HOTKEY'; keys: string[] }
  | { kind: 'LAUNCH'; path: string; args?: string[] }
  | { kind: 'OPEN_URL'; url: string }
  | { kind: 'OPEN_WORKSPACE'; path: string; ide?: string }
  | { kind: 'AI_PROMPT'; text: string; autoSubmit?: boolean; restoreClipboard?: boolean }
  | { kind: 'RUN_SCRIPT'; shell?: string; script: string }
  | { kind: 'SWITCH_PROFILE'; profileId: string }
  | { kind: 'SET_VARIABLE'; name: string; value: string }
  | { kind: 'MULTI_ACTION'; steps: MacroStep[] }
  | {
      kind: 'WEBHOOK';
      url: string;
      method?: string;
      headers?: Record<string, string>;
      body?: string | null;
    };

export interface HttpPollConfig {
  url: string;
  method?: string;
  headers?: Record<string, string>;
  body?: string | null;
  intervalSeconds: number;
  jsonPath?: string | null;
  prefix?: string | null;
  unit?: string | null;
}

export interface TileConfig {
  id: string;
  kind: TileKind;
  label: string;
  sublabel?: string | null;
  icon?: string | null;
  customIcon?: string | null;
  accentColor?: string | null;
  bgColor?: string | null;
  col: number;
  row: number;
  colSpan: number;
  rowSpan: number;
  action?: TileActionConfig | null;
  folderId?: string | null;
  httpPoll?: HttpPollConfig | null;
  orientation?: 'vertical' | 'horizontal' | string | null;
  volumeMode?: 'master' | 'app' | 'focused' | string | null;
  targetApp?: string | null;
  telemetryMode?: 'system' | 'game' | 'compact' | string | null;
  aiProviderId?: string | null;
  clock24h?: boolean | null;
  showSeconds?: boolean | null;
  condition?: TileCondition | null;
}

export interface DeckPage {
  id: string;
  name: string;
  tiles: TileConfig[];
}

export interface DeckFolder {
  id: string;
  name: string;
  parentId?: string | null;
  columns?: number | null;
  rows?: number | null;
  tiles: TileConfig[];
}

export interface DeckProfile {
  id: string;
  name: string;
  icon?: string | null;
  columns: number;
  rows: number;
  autoSwitchProcesses: string[];
  returnOnFocusLoss: boolean;
  pages: DeckPage[];
  folders: Record<string, DeckFolder>;
}

export interface DeckLayout {
  version: number;
  activeProfileId: string;
  profiles: DeckProfile[];
}

export interface ToastPayload {
  kind: 'info' | 'success' | 'warning' | 'error' | string;
  title: string;
  detail?: string | null;
}

export interface ProfileSwitchPayload {
  profileId: string;
  profileName: string;
  automatic: boolean;
  processName?: string | null;
  pinned: boolean;
}

export interface ActionResultPayload {
  tileId?: string | null;
  ok: boolean;
  message?: string | null;
  statusCode?: number | null;
}

export interface FullStatePayload {
  layout: DeckLayout;
  activeProfileId: string;
  profilePinned: boolean;
  focusedProcess: string;
  discord: DiscordState;
  media: MediaState;
  audio: AudioState;
  audioSessions: AudioSessionInfo[];
  audioDevices: AudioDeviceInfo[];
  system: SystemTelemetry;
  aiAgents: AiAgentSnapshot[];
  weather: WeatherState;
  variables: Record<string, string>;
}

export type ServerMessage =
  | { type: 'FULL_STATE'; payload: FullStatePayload }
  | { type: 'DISCORD_UPDATE'; payload: DiscordState }
  | { type: 'MEDIA_UPDATE'; payload: MediaState }
  | { type: 'AUDIO_UPDATE'; payload: AudioState }
  | { type: 'AUDIO_SESSIONS_UPDATE'; payload: AudioSessionInfo[] }
  | { type: 'AUDIO_DEVICES_UPDATE'; payload: AudioDeviceInfo[] }
  | { type: 'SYSTEM_UPDATE'; payload: SystemTelemetry }
  | { type: 'AI_UPDATE'; payload: AiAgentSnapshot[] }
  | { type: 'WEATHER_UPDATE'; payload: WeatherState }
  | { type: 'VARIABLES_UPDATE'; payload: Record<string, string> }
  | { type: 'LAYOUT_UPDATE'; payload: DeckLayout }
  | { type: 'PROFILE_SWITCH'; payload: ProfileSwitchPayload }
  | { type: 'TOAST'; payload: ToastPayload }
  | { type: 'ACTION_RESULT'; payload: ActionResultPayload };

export type ClientAction =
  | { kind: 'DISCORD_TOGGLE_MUTE' }
  | { kind: 'DISCORD_TOGGLE_DEAFEN' }
  | { kind: 'MEDIA_PLAY_PAUSE' }
  | { kind: 'MEDIA_NEXT' }
  | { kind: 'MEDIA_PREVIOUS' }
  | { kind: 'AUDIO_SET_VOLUME'; value: number }
  | { kind: 'AUDIO_TOGGLE_MUTE' }
  | { kind: 'AUDIO_SET_APP_VOLUME'; processName: string; value: number }
  | { kind: 'AUDIO_TOGGLE_APP_MUTE'; processName: string }
  | { kind: 'AUDIO_SET_FOCUSED_VOLUME'; value: number }
  | { kind: 'AUDIO_TOGGLE_FOCUSED_MUTE' }
  | { kind: 'AUDIO_SWITCH_DEVICE'; deviceId?: string | null; cycle?: boolean }
  | { kind: 'HOTKEY'; keys: string[] }
  | { kind: 'LAUNCH'; path: string; args?: string[] }
  | { kind: 'OPEN_URL'; url: string }
  | { kind: 'OPEN_WORKSPACE'; path: string; ide?: string }
  | { kind: 'AI_PROMPT'; text: string; autoSubmit?: boolean; restoreClipboard?: boolean }
  | { kind: 'RUN_SCRIPT'; shell?: string; script: string; tileId?: string }
  | { kind: 'SWITCH_PROFILE'; profileId: string }
  | { kind: 'SET_VARIABLE'; name: string; value: string }
  | { kind: 'MULTI_ACTION'; steps: MacroStep[]; tileId?: string }
  | {
      kind: 'WEBHOOK';
      url: string;
      method?: string;
      headers?: Record<string, string>;
      body?: string | null;
      tileId?: string;
    };

export interface AuthStatus {
  pinRequired: boolean;
  authenticated: boolean;
  isLocalhost: boolean;
}

export interface AiProviderConfigView {
  id: string;
  name: string;
  kind: string;
  enabled: boolean;
  hasApiKey: boolean;
  endpointUrl?: string | null;
  jsonPathUsed?: string | null;
  jsonPathLimit?: string | null;
  jsonPathStatus?: string | null;
  jsonPathResetsAt?: string | null;
  localPath?: string | null;
  command?: string | null;
  processNames: string[];
  budgetLimit?: number | null;
  unit?: string | null;
  pollIntervalSeconds: number;
}

export interface WeatherConfig {
  city: string;
  latitude?: number | null;
  longitude?: number | null;
  unit: 'celsius' | 'fahrenheit' | string;
  refreshMinutes: number;
}

export interface SetupInfo {
  version: string;
  lanIp: string;
  port: number;
  deckUrl: string;
  setupUrl: string;
  qrSvg: string;
  configDir: string;
  autostart: boolean;
  pinEnabled: boolean;
  connectedClients: number;
  discordConfig: {
    clientId: string;
    hasClientSecret: boolean;
    redirectUri: string;
    hasTokens: boolean;
    fallbackMuteKeys: string[];
    fallbackDeafenKeys: string[];
  };
  discordState: DiscordState;
  aiProviders: AiProviderConfigView[];
  weatherConfig: WeatherConfig;
  favoriteAudioDevices: string[];
  audioDevices: AudioDeviceInfo[];
  audioSessions: AudioSessionInfo[];
  customVariables: Record<string, string>;
  customIcons: string[];
}
