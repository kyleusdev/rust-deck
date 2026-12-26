import type {
  AudioDeviceInfo,
  AudioSessionInfo,
  AuthStatus,
  DeckLayout,
  SetupInfo,
  WeatherConfig,
} from '../types/deck';

const TOKEN_STORAGE_KEY = 'deckdaemon_token';

export function getStoredToken(): string {
  try {
    return localStorage.getItem(TOKEN_STORAGE_KEY) ?? '';
  } catch {
    return '';
  }
}

export function setStoredToken(token: string): void {
  try {
    if (token) {
      localStorage.setItem(TOKEN_STORAGE_KEY, token);
    } else {
      localStorage.removeItem(TOKEN_STORAGE_KEY);
    }
  } catch {
    // ignore storage errors
  }
}

async function apiFetch<T>(url: string, init?: RequestInit): Promise<T> {
  const token = getStoredToken();
  const headers = new Headers(init?.headers ?? {});
  if (token) {
    headers.set('x-deck-token', token);
  }
  if (init?.body && !headers.has('content-type')) {
    headers.set('content-type', 'application/json');
  }

  const res = await fetch(url, { ...init, headers });
  if (!res.ok) {
    let message = `HTTP ${res.status}`;
    try {
      const data = await res.json();
      if (data?.error) message = data.error;
    } catch {
      // ignore non-JSON body
    }
    throw new Error(message);
  }
  return res.json() as Promise<T>;
}

export function getAuthStatus(): Promise<AuthStatus> {
  return apiFetch<AuthStatus>('/api/auth/status');
}

export async function verifyPin(
  pin: string,
): Promise<{ ok: boolean; token?: string; error?: string }> {
  const res = await fetch('/api/auth/verify', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ pin }),
  });
  const data = await res.json();
  if (res.ok && data.ok && typeof data.token === 'string') {
    setStoredToken(data.token);
  }
  return data;
}

export function getSetupInfo(): Promise<SetupInfo> {
  return apiFetch<SetupInfo>('/api/setup/info');
}

export function updateSetupConfig(payload: {
  port?: number;
  pin?: string;
  clearPin?: boolean;
  autostart?: boolean;
  discordClientId?: string;
  discordClientSecret?: string;
  discordRedirectUri?: string;
  fallbackMuteKeys?: string[];
  fallbackDeafenKeys?: string[];
  aiProviders?: Array<{
    id: string;
    name: string;
    kind: string;
    enabled: boolean;
    apiKey?: string;
    clearApiKey?: boolean;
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
  }>;
  weather?: WeatherConfig;
  favoriteAudioDevices?: string[];
}): Promise<{ ok: boolean; restartNeeded: boolean }> {
  return apiFetch('/api/setup/config', {
    method: 'POST',
    body: JSON.stringify(payload),
  });
}

export function triggerDiscordAuthorize(): Promise<{ ok: boolean }> {
  return apiFetch('/api/setup/discord/authorize', { method: 'POST' });
}

export function disconnectDiscord(): Promise<{ ok: boolean }> {
  return apiFetch('/api/setup/discord/disconnect', { method: 'POST' });
}

export function getLayout(): Promise<DeckLayout> {
  return apiFetch<DeckLayout>('/api/layout');
}

export function saveLayout(layout: DeckLayout): Promise<DeckLayout> {
  return apiFetch<DeckLayout>('/api/layout', {
    method: 'PUT',
    body: JSON.stringify(layout),
  });
}

export function resetLayout(): Promise<DeckLayout> {
  return apiFetch<DeckLayout>('/api/layout/reset', { method: 'POST' });
}

export function getAudioSessions(): Promise<AudioSessionInfo[]> {
  return apiFetch<AudioSessionInfo[]>('/api/audio/sessions');
}

export function getAudioDevices(): Promise<AudioDeviceInfo[]> {
  return apiFetch<AudioDeviceInfo[]>('/api/audio/devices');
}

export function switchAudioDevice(payload: {
  deviceId?: string | null;
  cycle?: boolean;
}): Promise<{ ok: boolean }> {
  return apiFetch('/api/audio/device', {
    method: 'POST',
    body: JSON.stringify(payload),
  });
}

export function pickFile(): Promise<{ path: string | null }> {
  return apiFetch('/api/system/pick-file', { method: 'POST' });
}

export function pickFolder(): Promise<{ path: string | null }> {
  return apiFetch('/api/system/pick-folder', { method: 'POST' });
}

export function searchWeatherCity(query: string): Promise<{
  results: Array<{
    name: string;
    country?: string;
    admin1?: string;
    latitude: number;
    longitude: number;
  }>;
}> {
  return apiFetch(`/api/weather/search?q=${encodeURIComponent(query)}`);
}

export function refreshAiAgents(): Promise<{ ok: boolean }> {
  return apiFetch('/api/ai/refresh', { method: 'POST' });
}

export function uploadCustomIcon(
  name: string,
  dataBase64: string,
): Promise<{ ok: boolean; name: string; icons: string[] }> {
  return apiFetch('/api/icons', {
    method: 'POST',
    body: JSON.stringify({ name, dataBase64 }),
  });
}

export function deleteCustomIcon(name: string): Promise<{ ok: boolean; icons: string[] }> {
  return apiFetch(`/api/icons/${encodeURIComponent(name)}`, { method: 'DELETE' });
}

export function setCustomVariable(name: string, value: string): Promise<{ ok: boolean }> {
  return apiFetch(`/api/variables/${encodeURIComponent(name)}`, {
    method: 'PUT',
    body: JSON.stringify({ value }),
  });
}

export function deleteCustomVariable(name: string): Promise<{ ok: boolean }> {
  return apiFetch(`/api/variables/${encodeURIComponent(name)}`, { method: 'DELETE' });
}

export function exportBackup(): Promise<unknown> {
  return apiFetch('/api/backup/export');
}

export function importBackup(bundle: unknown): Promise<{ ok: boolean }> {
  return apiFetch('/api/backup/import', {
    method: 'POST',
    body: JSON.stringify(bundle),
  });
}

export function pollHttpEndpoint(payload: {
  url: string;
  method?: string;
  headers?: Record<string, string>;
  body?: string | null;
  jsonPath?: string | null;
}): Promise<{
  ok: boolean;
  statusCode?: number | null;
  value?: string | null;
  error?: string | null;
}> {
  return apiFetch('/api/http/poll', {
    method: 'POST',
    body: JSON.stringify(payload),
  });
}
