import { create } from 'zustand';
import { getAuthStatus, getStoredToken, setStoredToken } from '../lib/api';
import type {
  AiAgentSnapshot,
  AudioDeviceInfo,
  AudioSessionInfo,
  AudioState,
  ClientAction,
  DeckLayout,
  DeckProfile,
  DiscordState,
  MediaState,
  ServerMessage,
  SystemTelemetry,
  ToastPayload,
  WeatherState,
} from '../types/deck';

export type ConnectionStatus = 'connecting' | 'connected' | 'reconnecting' | 'auth_required';

export interface TileFeedback {
  ok: boolean;
  message?: string | null;
  ts: number;
}

export interface LiveToast extends ToastPayload {
  id: number;
}

interface DeckStoreState {
  connectionStatus: ConnectionStatus;
  hasConnectedOnce: boolean;
  token: string;
  layout: DeckLayout | null;
  activeProfileId: string;
  profilePinned: boolean;
  activePageIndex: number;
  folderStack: string[];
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
  tileFeedback: Record<string, TileFeedback>;
  toast: LiveToast | null;

  connect: () => void;
  disconnect: () => void;
  setTokenAndReconnect: (token: string) => void;
  setActivePageIndex: (idx: number) => void;
  openFolder: (folderId: string) => void;
  popFolder: () => void;
  resetFolders: () => void;
  switchProfile: (profileId: string) => void;
  toggleProfilePin: () => void;
  setAudioLocal: (volume: number) => void;
  setAppAudioLocal: (processName: string, volume: number) => void;
  sendAction: (action: ClientAction) => void;
  setLayoutLocal: (layout: DeckLayout) => void;
  pushToast: (toast: ToastPayload) => void;
  getActiveProfile: () => DeckProfile | null;
}

let socket: WebSocket | null = null;
let reconnectTimer: number | null = null;
let toastTimer: number | null = null;
let toastSeq = 1;
let reconnectDelayMs = 1000;
let manualClose = false;
let listenersBound = false;

export const useDeckStore = create<DeckStoreState>((set, get) => {
  const clearReconnectTimer = () => {
    if (reconnectTimer !== null) {
      window.clearTimeout(reconnectTimer);
      reconnectTimer = null;
    }
  };

  const pushToastInternal = (payload: ToastPayload) => {
    const id = ++toastSeq;
    set({ toast: { ...payload, id } });
    if (toastTimer !== null) window.clearTimeout(toastTimer);
    toastTimer = window.setTimeout(() => {
      set((s) => (s.toast?.id === id ? { toast: null } : s));
    }, 2400);
  };

  const scheduleReconnect = () => {
    clearReconnectTimer();
    if (manualClose) return;
    if (get().connectionStatus === 'auth_required') return;

    set((s) => ({
      connectionStatus: s.hasConnectedOnce ? 'reconnecting' : 'connecting',
    }));

    const delay = reconnectDelayMs;
    reconnectDelayMs = Math.min(reconnectDelayMs * 1.75, 6000);
    reconnectTimer = window.setTimeout(() => {
      void openSocket();
    }, delay);
  };

  const openSocket = async () => {
    clearReconnectTimer();
    if (manualClose) return;

    try {
      const auth = await getAuthStatus();
      if (auth.pinRequired && !auth.authenticated) {
        set({ connectionStatus: 'auth_required' });
        return;
      }
    } catch {
      scheduleReconnect();
      return;
    }

    if (
      socket &&
      (socket.readyState === WebSocket.OPEN || socket.readyState === WebSocket.CONNECTING)
    ) {
      return;
    }

    const proto = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
    const token = get().token || getStoredToken();
    const qs = token ? `?token=${encodeURIComponent(token)}` : '';
    const wsUrl = `${proto}//${window.location.host}/ws${qs}`;

    try {
      const ws = new WebSocket(wsUrl);
      socket = ws;

      ws.onopen = () => {
        reconnectDelayMs = 1000;
        set({ connectionStatus: 'connected', hasConnectedOnce: true });
      };

      ws.onmessage = (event) => {
        try {
          const msg = JSON.parse(event.data) as ServerMessage;
          switch (msg.type) {
            case 'FULL_STATE': {
              const layout = msg.payload.layout;
              const activePid = msg.payload.activeProfileId || layout.profiles[0]?.id || '';
              set({
                layout,
                activeProfileId: activePid,
                profilePinned: msg.payload.profilePinned,
                focusedProcess: msg.payload.focusedProcess,
                discord: msg.payload.discord,
                media: msg.payload.media,
                audio: msg.payload.audio,
                audioSessions: msg.payload.audioSessions ?? [],
                audioDevices: msg.payload.audioDevices ?? [],
                system: msg.payload.system,
                aiAgents: msg.payload.aiAgents ?? [],
                weather: msg.payload.weather,
                variables: msg.payload.variables ?? {},
              });
              break;
            }
            case 'DISCORD_UPDATE':
              set({ discord: msg.payload });
              break;
            case 'MEDIA_UPDATE':
              set({ media: msg.payload });
              break;
            case 'AUDIO_UPDATE':
              set({ audio: msg.payload });
              break;
            case 'AUDIO_SESSIONS_UPDATE':
              set({ audioSessions: msg.payload });
              break;
            case 'AUDIO_DEVICES_UPDATE':
              set({ audioDevices: msg.payload });
              break;
            case 'SYSTEM_UPDATE':
              set({
                system: msg.payload,
                focusedProcess: msg.payload.focusedProcess || get().focusedProcess,
              });
              break;
            case 'AI_UPDATE':
              set({ aiAgents: msg.payload });
              break;
            case 'WEATHER_UPDATE':
              set({ weather: msg.payload });
              break;
            case 'VARIABLES_UPDATE':
              set({ variables: msg.payload });
              break;
            case 'LAYOUT_UPDATE': {
              const nextLayout = msg.payload;
              set((state) => {
                const exists = nextLayout.profiles.some((p) => p.id === state.activeProfileId);
                const nextPid = exists
                  ? state.activeProfileId
                  : nextLayout.activeProfileId || nextLayout.profiles[0]?.id || '';
                const prof = nextLayout.profiles.find((p) => p.id === nextPid);
                return {
                  layout: nextLayout,
                  activeProfileId: nextPid,
                  activePageIndex: Math.min(
                    state.activePageIndex,
                    Math.max(0, (prof?.pages.length ?? 1) - 1),
                  ),
                };
              });
              break;
            }
            case 'PROFILE_SWITCH':
              set((state) => ({
                activeProfileId: msg.payload.profileId,
                profilePinned: msg.payload.pinned,
                activePageIndex:
                  msg.payload.profileId !== state.activeProfileId ? 0 : state.activePageIndex,
                folderStack:
                  msg.payload.profileId !== state.activeProfileId ? [] : state.folderStack,
              }));
              break;
            case 'TOAST':
              pushToastInternal(msg.payload);
              break;
            case 'ACTION_RESULT':
              if (msg.payload.tileId) {
                const tileId = msg.payload.tileId;
                set((state) => ({
                  tileFeedback: {
                    ...state.tileFeedback,
                    [tileId]: {
                      ok: msg.payload.ok,
                      message: msg.payload.message,
                      ts: Date.now(),
                    },
                  },
                }));
              }
              break;
          }
        } catch {
          // ignore malformed messages
        }
      };

      ws.onclose = () => {
        if (socket === ws) socket = null;
        if (!manualClose) scheduleReconnect();
      };

      ws.onerror = () => {
        try {
          ws.close();
        } catch {
          // ignore
        }
      };
    } catch {
      scheduleReconnect();
    }
  };

  const bindWindowListeners = () => {
    if (listenersBound) return;
    listenersBound = true;
    const tryResume = () => {
      if (manualClose) return;
      if (document.visibilityState === 'visible') {
        if (!socket || socket.readyState === WebSocket.CLOSED) {
          reconnectDelayMs = 1000;
          void openSocket();
        }
      }
    };
    window.addEventListener('online', tryResume);
    document.addEventListener('visibilitychange', tryResume);
  };

  return {
    connectionStatus: 'connecting',
    hasConnectedOnce: false,
    token: getStoredToken(),
    layout: null,
    activeProfileId: 'profile-default',
    profilePinned: false,
    activePageIndex: 0,
    folderStack: [],
    focusedProcess: '',
    discord: {
      connected: false,
      configured: false,
      authenticated: false,
      mute: false,
      deaf: false,
      statusMessage: null,
    },
    media: {
      title: '',
      artist: '',
      album: '',
      status: 'Stopped',
      appId: '',
      coverHash: null,
    },
    audio: {
      volume: 50,
      muted: false,
      deviceName: 'Default Audio',
      deviceId: '',
    },
    audioSessions: [],
    audioDevices: [],
    system: {
      cpu: 0,
      ramUsedGb: 0,
      ramTotalGb: 0,
      ramPercent: 0,
      gpuPercent: null,
      gpuTempC: null,
      vramUsedMb: null,
      vramTotalMb: null,
      gpuName: null,
      netDownKbps: 0,
      netUpKbps: 0,
      focusedProcess: '',
      game: {
        running: false,
        name: '',
        processName: '',
        fps: null,
        frameTimeMs: null,
        gpuPercent: null,
        vramMb: null,
        ramMb: null,
        sessionSeconds: 0,
      },
    },
    aiAgents: [],
    weather: {
      configured: false,
      city: '',
      temperature: null,
      apparentTemperature: null,
      high: null,
      low: null,
      humidity: null,
      windSpeed: null,
      windUnit: 'km/h',
      tempUnit: '°C',
      weatherCode: null,
      condition: 'Not configured',
      isDay: true,
      updatedAt: null,
    },
    variables: {},
    tileFeedback: {},
    toast: null,

    connect: () => {
      manualClose = false;
      bindWindowListeners();
      void openSocket();
    },

    disconnect: () => {
      manualClose = true;
      clearReconnectTimer();
      if (socket) {
        try {
          socket.close();
        } catch {
          // ignore
        }
        socket = null;
      }
    },

    setTokenAndReconnect: (token: string) => {
      setStoredToken(token);
      set({ token, connectionStatus: 'connecting' });
      manualClose = false;
      reconnectDelayMs = 1000;
      if (socket) {
        try {
          socket.close();
        } catch {
          // ignore
        }
        socket = null;
      }
      void openSocket();
    },

    setActivePageIndex: (idx: number) => {
      const profile = get().getActiveProfile();
      const pagesLen = profile?.pages.length ?? 1;
      set({
        activePageIndex: Math.max(0, Math.min(idx, Math.max(0, pagesLen - 1))),
        folderStack: [],
      });
    },

    openFolder: (folderId: string) => {
      set((s) => ({ folderStack: [...s.folderStack, folderId] }));
    },

    popFolder: () => {
      set((s) => ({ folderStack: s.folderStack.slice(0, -1) }));
    },

    resetFolders: () => set({ folderStack: [] }),

    switchProfile: (profileId: string) => {
      set({ activeProfileId: profileId, activePageIndex: 0, folderStack: [] });
      if (socket && socket.readyState === WebSocket.OPEN) {
        socket.send(JSON.stringify({ type: 'SWITCH_PROFILE', payload: { profileId } }));
      }
    },

    toggleProfilePin: () => {
      const next = !get().profilePinned;
      set({ profilePinned: next });
      if (socket && socket.readyState === WebSocket.OPEN) {
        socket.send(JSON.stringify({ type: 'SET_PROFILE_PIN', payload: { pinned: next } }));
      }
    },

    setAudioLocal: (volume: number) => {
      set((state) => ({
        audio: { ...state.audio, volume: Math.max(0, Math.min(100, Math.round(volume))) },
      }));
    },

    setAppAudioLocal: (processName: string, volume: number) => {
      const lower = processName.toLowerCase();
      set((state) => ({
        audioSessions: state.audioSessions.map((sess) =>
          sess.processName.toLowerCase() === lower
            ? { ...sess, volume: Math.max(0, Math.min(100, Math.round(volume))) }
            : sess,
        ),
      }));
    },

    sendAction: (action: ClientAction) => {
      if (socket && socket.readyState === WebSocket.OPEN) {
        socket.send(JSON.stringify({ type: 'ACTION', payload: action }));
      }
    },

    setLayoutLocal: (layout: DeckLayout) => set({ layout }),

    pushToast: pushToastInternal,

    getActiveProfile: () => {
      const { layout, activeProfileId } = get();
      if (!layout || layout.profiles.length === 0) return null;
      return layout.profiles.find((p) => p.id === activeProfileId) ?? layout.profiles[0];
    },
  };
});
