import { useState } from 'react';
import {
  Bot,
  Check,
  CloudSun,
  Copy,
  Plus,
  RefreshCw,
  Save,
  Search,
  Speaker,
  Trash2,
  Unplug,
} from 'lucide-react';
import {
  disconnectDiscord,
  pickFolder,
  refreshAiAgents,
  searchWeatherCity,
  switchAudioDevice,
  triggerDiscordAuthorize,
  updateSetupConfig,
} from '../../lib/api';
import { useDeckStore } from '../../store/useDeckStore';
import type { AiProviderConfigView, SetupInfo, WeatherConfig } from '../../types/deck';

interface IntegrationsPanelProps {
  info: SetupInfo;
  onReload: () => Promise<void>;
  onToast: (kind: 'ok' | 'err', text: string) => void;
}

const inputCls =
  'h-9 w-full rounded-md border border-[#24242C] bg-[#09090B] px-3 text-[13px] text-[#F4F4F5] placeholder:text-[#52525B] focus:border-[#3B82F6] focus:outline-none';

export function IntegrationsPanel({ info, onReload, onToast }: IntegrationsPanelProps) {
  const liveDiscord = useDeckStore((s) => s.discord);
  const liveAi = useDeckStore((s) => s.aiAgents);
  const liveWeather = useDeckStore((s) => s.weather);
  const liveDevices = useDeckStore((s) => s.audioDevices);
  const liveSessions = useDeckStore((s) => s.audioSessions);

  const [clientId, setClientId] = useState(info.discordConfig.clientId);
  const [clientSecret, setClientSecret] = useState('');
  const [redirectUri, setRedirectUri] = useState(info.discordConfig.redirectUri);
  const [fallbackMute, setFallbackMute] = useState(info.discordConfig.fallbackMuteKeys.join('+'));
  const [fallbackDeafen, setFallbackDeafen] = useState(
    info.discordConfig.fallbackDeafenKeys.join('+'),
  );
  const [copiedRedirect, setCopiedRedirect] = useState(false);

  const [providers, setProviders] = useState<
    Array<AiProviderConfigView & { newApiKey?: string }>
  >(() => info.aiProviders.map((p) => ({ ...p })));

  const [weather, setWeather] = useState<WeatherConfig>(() => ({ ...info.weatherConfig }));
  const [cityQuery, setCityQuery] = useState(info.weatherConfig.city);
  const [cityResults, setCityResults] = useState<
    Array<{ name: string; country?: string; admin1?: string; latitude: number; longitude: number }>
  >([]);

  const [favDevices, setFavDevices] = useState<string[]>(info.favoriteAudioDevices);
  const [saving, setSaving] = useState(false);

  const devices = liveDevices.length > 0 ? liveDevices : info.audioDevices;
  const sessions = liveSessions.length > 0 ? liveSessions : info.audioSessions;
  const discordStatus = liveDiscord.configured ? liveDiscord : info.discordState;

  const saveAllIntegrations = async () => {
    setSaving(true);
    try {
      const splitKeys = (raw: string) =>
        raw
          .split(/[+,]/)
          .map((s) => s.trim())
          .filter(Boolean);

      await updateSetupConfig({
        discordClientId: clientId.trim(),
        discordClientSecret: clientSecret.trim() || undefined,
        discordRedirectUri: redirectUri.trim(),
        fallbackMuteKeys: splitKeys(fallbackMute),
        fallbackDeafenKeys: splitKeys(fallbackDeafen),
        aiProviders: providers.map((p) => ({
          id: p.id,
          name: p.name,
          kind: p.kind,
          enabled: p.enabled,
          apiKey: p.newApiKey?.trim() || undefined,
          endpointUrl: p.endpointUrl ?? null,
          jsonPathUsed: p.jsonPathUsed ?? null,
          jsonPathLimit: p.jsonPathLimit ?? null,
          jsonPathStatus: p.jsonPathStatus ?? null,
          jsonPathResetsAt: p.jsonPathResetsAt ?? null,
          localPath: p.localPath ?? null,
          command: p.command ?? null,
          processNames: p.processNames,
          budgetLimit: p.budgetLimit ?? null,
          unit: p.unit ?? null,
          pollIntervalSeconds: p.pollIntervalSeconds,
        })),
        weather,
        favoriteAudioDevices: favDevices,
      });

      setClientSecret('');
      await onReload();
      onToast('ok', 'Integrations saved and synced');
    } catch (e) {
      onToast('err', e instanceof Error ? e.message : 'Failed to save integrations');
    } finally {
      setSaving(false);
    }
  };

  const addCustomProvider = () => {
    const id = `custom-${Date.now().toString(36)}`;
    setProviders((prev) => [
      ...prev,
      {
        id,
        name: 'Custom AI API',
        kind: 'custom_rest',
        enabled: true,
        hasApiKey: false,
        endpointUrl: 'https://',
        jsonPathUsed: 'usage.used',
        jsonPathLimit: 'usage.limit',
        jsonPathStatus: 'status',
        jsonPathResetsAt: null,
        localPath: null,
        command: null,
        processNames: [],
        budgetLimit: 100,
        unit: 'USD',
        pollIntervalSeconds: 30,
      },
    ]);
  };

  const runCitySearch = async () => {
    if (!cityQuery.trim()) return;
    try {
      const res = await searchWeatherCity(cityQuery);
      setCityResults(res.results);
      if (res.results.length === 0) onToast('err', 'No matching city found');
    } catch {
      onToast('err', 'City search failed');
    }
  };

  return (
    <div className="mx-auto max-w-5xl space-y-6 pb-10">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-[16px] font-medium text-[#F4F4F5]">Built-In Integrations</h2>
          <p className="text-[12px] text-[#71717A]">
            API keys and tokens are stored strictly in local config.json and never exposed to tablets.
          </p>
        </div>
        <button
          type="button"
          disabled={saving}
          onClick={() => void saveAllIntegrations()}
          className="inline-flex h-9 items-center gap-2 rounded-lg bg-[#F4F4F5] px-4 text-[13px] font-medium text-[#09090B] hover:bg-white disabled:opacity-50"
        >
          <Save className="h-3.5 w-3.5 stroke-[1.8]" />
          {saving ? 'Saving…' : 'Save All Integrations'}
        </button>
      </div>

      <section className="rounded-[12px] border border-[#222227] bg-[#111114] p-5">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-2.5">
            <Bot className="h-4 w-4 text-[#D4D4D8]" />
            <div>
              <h3 className="text-[14px] font-medium text-[#F4F4F5]">AI Agent Monitors</h3>
              <p className="text-[12px] text-[#71717A]">
                Track local coding agents (Antigravity, Claude, Gemini, OpenCode) and API rate limits/quotas.
              </p>
            </div>
          </div>
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={() =>
                void refreshAiAgents()
                  .then(() => onToast('ok', 'Refreshing AI agent monitors…'))
                  .catch(() => {})
              }
              className="inline-flex h-8 items-center gap-1.5 rounded-md border border-[#24242C] bg-[#16161C] px-2.5 text-[12px] text-[#D4D4D8] hover:border-[#34343E]"
            >
              <RefreshCw className="h-3.5 w-3.5" />
              Refresh
            </button>
            <button
              type="button"
              onClick={addCustomProvider}
              className="inline-flex h-8 items-center gap-1.5 rounded-md border border-[#24242C] bg-[#16161C] px-2.5 text-[12px] text-[#D4D4D8] hover:border-[#3B82F6]"
            >
              <Plus className="h-3.5 w-3.5" />
              Add Provider
            </button>
          </div>
        </div>

        <div className="mt-4 grid grid-cols-1 gap-3 md:grid-cols-2">
          {providers.map((p, idx) => {
            const snap = liveAi.find((a) => a.id === p.id);
            const isApiKind =
              p.kind === 'openai' || p.kind === 'anthropic' || p.kind === 'custom_rest';
            return (
              <div
                key={p.id}
                className="space-y-3 rounded-lg border border-[#1F1F27] bg-[#0B0B0E] p-3.5"
              >
                <div className="flex items-center justify-between gap-2">
                  <div className="flex min-w-0 items-center gap-2">
                    <input
                      type="checkbox"
                      checked={p.enabled}
                      onChange={(e) => {
                        const copy = [...providers];
                        copy[idx] = { ...p, enabled: e.target.checked };
                        setProviders(copy);
                      }}
                      className="accent-[#3B82F6]"
                    />
                    <input
                      type="text"
                      value={p.name}
                      onChange={(e) => {
                        const copy = [...providers];
                        copy[idx] = { ...p, name: e.target.value };
                        setProviders(copy);
                      }}
                      className="h-7 min-w-0 flex-1 rounded border border-transparent bg-transparent px-1 text-[13px] font-medium text-[#F4F4F5] hover:border-[#24242C] focus:border-[#3B82F6] focus:bg-[#09090B] focus:outline-none"
                    />
                  </div>
                  <div className="flex items-center gap-1.5">
                    <span className="rounded-full border border-[#222227] bg-[#111114] px-2 py-0.5 font-mono text-[10px] text-[#A1A1AA]">
                      {snap ? snap.status : p.kind}
                    </span>
                    <button
                      type="button"
                      onClick={() => setProviders(providers.filter((_, i) => i !== idx))}
                      className="p-1 text-[#52525B] hover:text-[#E11D48]"
                      title="Remove provider"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </button>
                  </div>
                </div>

                <div className="grid grid-cols-2 gap-2">
                  <select
                    value={p.kind}
                    onChange={(e) => {
                      const copy = [...providers];
                      copy[idx] = { ...p, kind: e.target.value };
                      setProviders(copy);
                    }}
                    className="h-8 rounded-md border border-[#24242C] bg-[#09090B] px-2 text-[12px] text-[#D4D4D8]"
                  >
                    <option value="antigravity">Antigravity (Local)</option>
                    <option value="claude_code">Claude Code (Local)</option>
                    <option value="gemini">Gemini CLI (Local)</option>
                    <option value="opencode">OpenCode (Local)</option>
                    <option value="openai">OpenAI API</option>
                    <option value="anthropic">Anthropic API</option>
                    <option value="custom_rest">Custom REST JSON</option>
                    <option value="local_command">Local CLI Command</option>
                  </select>

                  {isApiKind ? (
                    <input
                      type="password"
                      value={p.newApiKey ?? ''}
                      onChange={(e) => {
                        const copy = [...providers];
                        copy[idx] = { ...p, newApiKey: e.target.value };
                        setProviders(copy);
                      }}
                      placeholder={p.hasApiKey ? 'API key saved' : 'API Key (optional)'}
                      className="h-8 rounded-md border border-[#24242C] bg-[#09090B] px-2 text-[12px] text-[#F4F4F5] placeholder:text-[#52525B]"
                    />
                  ) : (
                    <div className="flex gap-1">
                      <input
                        type="text"
                        value={p.localPath ?? ''}
                        onChange={(e) => {
                          const copy = [...providers];
                          copy[idx] = { ...p, localPath: e.target.value || null };
                          setProviders(copy);
                        }}
                        placeholder="Default session path"
                        className="h-8 min-w-0 flex-1 rounded-md border border-[#24242C] bg-[#09090B] px-2 font-mono text-[11px] text-[#F4F4F5]"
                      />
                      <button
                        type="button"
                        onClick={async () => {
                          try {
                            const r = await pickFolder();
                            if (r.path) {
                              const copy = [...providers];
                              copy[idx] = { ...p, localPath: r.path };
                              setProviders(copy);
                            }
                          } catch {
                            // ignore
                          }
                        }}
                        className="h-8 rounded-md border border-[#24242C] bg-[#141418] px-2 text-[11px] text-[#A1A1AA] hover:text-white"
                      >
                        …
                      </button>
                    </div>
                  )}
                </div>

                {p.kind === 'custom_rest' && (
                  <div className="grid grid-cols-3 gap-1.5">
                    <input
                      type="text"
                      value={p.endpointUrl ?? ''}
                      onChange={(e) => {
                        const copy = [...providers];
                        copy[idx] = { ...p, endpointUrl: e.target.value || null };
                        setProviders(copy);
                      }}
                      placeholder="https://api..."
                      className="col-span-3 h-7 rounded border border-[#24242C] bg-[#09090B] px-2 font-mono text-[11px] text-[#F4F4F5]"
                    />
                    <input
                      type="text"
                      value={p.jsonPathUsed ?? ''}
                      onChange={(e) => {
                        const copy = [...providers];
                        copy[idx] = { ...p, jsonPathUsed: e.target.value || null };
                        setProviders(copy);
                      }}
                      placeholder="used path"
                      className="h-7 rounded border border-[#24242C] bg-[#09090B] px-2 font-mono text-[10px] text-[#F4F4F5]"
                    />
                    <input
                      type="text"
                      value={p.jsonPathLimit ?? ''}
                      onChange={(e) => {
                        const copy = [...providers];
                        copy[idx] = { ...p, jsonPathLimit: e.target.value || null };
                        setProviders(copy);
                      }}
                      placeholder="limit path"
                      className="h-7 rounded border border-[#24242C] bg-[#09090B] px-2 font-mono text-[10px] text-[#F4F4F5]"
                    />
                    <input
                      type="text"
                      value={p.jsonPathStatus ?? ''}
                      onChange={(e) => {
                        const copy = [...providers];
                        copy[idx] = { ...p, jsonPathStatus: e.target.value || null };
                        setProviders(copy);
                      }}
                      placeholder="status path"
                      className="h-7 rounded border border-[#24242C] bg-[#09090B] px-2 font-mono text-[10px] text-[#F4F4F5]"
                    />
                  </div>
                )}

                {p.kind === 'local_command' && (
                  <input
                    type="text"
                    value={p.command ?? ''}
                    onChange={(e) => {
                      const copy = [...providers];
                      copy[idx] = { ...p, command: e.target.value || null };
                      setProviders(copy);
                    }}
                    placeholder='PowerShell returning JSON {"status":"idle","used":40,"limit":100}'
                    className="h-7 w-full rounded border border-[#24242C] bg-[#09090B] px-2 font-mono text-[11px] text-[#F4F4F5]"
                  />
                )}
              </div>
            );
          })}
        </div>
      </section>

      <div className="grid grid-cols-1 gap-6 lg:grid-cols-2">
        <section className="flex flex-col gap-3.5 rounded-[12px] border border-[#222227] bg-[#111114] p-5">
          <div className="flex items-start justify-between gap-2">
            <div>
              <h3 className="text-[14px] font-medium text-[#F4F4F5]">Discord Local RPC</h3>
              <p className="text-[12px] text-[#71717A]">
                Named pipe sync for live mute/deafen state.
              </p>
            </div>
            <span className="inline-flex items-center gap-1.5 rounded-full border border-[#222227] bg-[#09090B] px-2.5 py-0.5 text-[11px] text-[#D4D4D8]">
              <span
                className={`h-1.5 w-1.5 rounded-full ${
                  discordStatus.connected && discordStatus.authenticated
                    ? 'bg-emerald-500'
                    : discordStatus.configured
                      ? 'bg-amber-500'
                      : 'bg-[#52525B]'
                }`}
              />
              {discordStatus.connected && discordStatus.authenticated
                ? 'Connected'
                : discordStatus.configured
                  ? 'Pending'
                  : 'Fallback'}
            </span>
          </div>

          <input
            type="text"
            value={clientId}
            onChange={(e) => setClientId(e.target.value)}
            placeholder="Discord Application Client ID"
            className={inputCls}
          />
          <input
            type="password"
            value={clientSecret}
            onChange={(e) => setClientSecret(e.target.value)}
            placeholder={
              info.discordConfig.hasClientSecret
                ? 'Client Secret saved (leave blank to keep)'
                : 'Discord OAuth2 Client Secret'
            }
            className={inputCls}
          />
          <div className="flex gap-2">
            <input
              type="text"
              value={redirectUri}
              onChange={(e) => setRedirectUri(e.target.value)}
              className={`${inputCls} font-mono text-[11px]`}
            />
            <button
              type="button"
              aria-label="Copy redirect URI"
              onClick={async () => {
                await navigator.clipboard.writeText(redirectUri).catch(() => {});
                setCopiedRedirect(true);
                window.setTimeout(() => setCopiedRedirect(false), 1500);
              }}
              className="inline-flex h-9 shrink-0 items-center justify-center rounded-md border border-[#24242C] bg-[#16161C] px-2.5 text-[#A1A1AA] hover:text-white"
            >
              {copiedRedirect ? (
                <Check className="h-3.5 w-3.5 text-emerald-500" />
              ) : (
                <Copy className="h-3.5 w-3.5" />
              )}
            </button>
          </div>
          <div className="grid grid-cols-2 gap-2">
            <input
              type="text"
              value={fallbackMute}
              onChange={(e) => setFallbackMute(e.target.value)}
              placeholder="Fallback Mute (F13)"
              className={`${inputCls} font-mono text-[12px]`}
            />
            <input
              type="text"
              value={fallbackDeafen}
              onChange={(e) => setFallbackDeafen(e.target.value)}
              placeholder="Fallback Deafen (F14)"
              className={`${inputCls} font-mono text-[12px]`}
            />
          </div>
          <div className="flex items-center gap-2 pt-1">
            <button
              type="button"
              disabled={!clientId.trim()}
              onClick={() =>
                void triggerDiscordAuthorize()
                  .then(() => onToast('ok', 'Authorization prompt sent to Discord'))
                  .catch(() => onToast('err', 'Discord authorize failed'))
              }
              className="inline-flex h-8 items-center gap-1.5 rounded-md border border-[#2C2C35] bg-[#18181E] px-3 text-[12px] text-[#F4F4F5] hover:border-[#3B82F6] disabled:opacity-40"
            >
              <RefreshCw className="h-3.5 w-3.5" />
              Authorize in Discord
            </button>
            {info.discordConfig.hasTokens && (
              <button
                type="button"
                onClick={() =>
                  void disconnectDiscord()
                    .then(() => onReload())
                    .then(() => onToast('ok', 'Discord tokens cleared'))
                }
                className="inline-flex h-8 items-center gap-1.5 rounded-md border border-[#24242C] px-3 text-[12px] text-[#A1A1AA] hover:text-[#E11D48]"
              >
                <Unplug className="h-3.5 w-3.5" />
                Clear Tokens
              </button>
            )}
          </div>
        </section>

        <section className="flex flex-col gap-3.5 rounded-[12px] border border-[#222227] bg-[#111114] p-5">
          <div className="flex items-start justify-between gap-3">
            <div className="flex items-start gap-2.5">
              <CloudSun className="mt-0.5 h-4 w-4 shrink-0 text-[#D4D4D8]" />
              <div>
                <h3 className="text-[14px] font-medium text-[#F4F4F5]">Weather (Open-Meteo)</h3>
                <p className="text-[12px] text-[#71717A]">Free forecast feed — no API key required.</p>
              </div>
            </div>
            {liveWeather.temperature != null && (
              <span className="shrink-0 whitespace-nowrap rounded-full border border-[#222227] bg-[#09090B] px-2.5 py-0.5 font-mono text-[11px] text-[#F4F4F5]">
                {Math.round(liveWeather.temperature)}
                {liveWeather.tempUnit} · {liveWeather.condition}
              </span>
            )}
          </div>

          <div className="flex gap-2">
            <input
              type="text"
              value={cityQuery}
              onChange={(e) => setCityQuery(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') {
                  e.preventDefault();
                  void runCitySearch();
                }
              }}
              placeholder="Search city (e.g. Berlin, Tokyo, Austin)"
              className={inputCls}
            />
            <button
              type="button"
              onClick={() => void runCitySearch()}
              className="inline-flex h-9 shrink-0 items-center gap-1.5 rounded-md border border-[#24242C] bg-[#16161C] px-3 text-[12px] text-[#E4E4E7] hover:border-[#3B82F6]"
            >
              <Search className="h-3.5 w-3.5" />
              Find
            </button>
          </div>

          {cityResults.length > 0 && (
            <div className="space-y-1 rounded-lg border border-[#1E1E25] bg-[#09090B] p-1.5">
              {cityResults.map((c, i) => (
                <button
                  key={`${c.name}-${i}`}
                  type="button"
                  onClick={() => {
                    setWeather({
                      ...weather,
                      city: c.name,
                      latitude: c.latitude,
                      longitude: c.longitude,
                    });
                    setCityQuery(c.name);
                    setCityResults([]);
                  }}
                  className="flex w-full items-center justify-between rounded px-2.5 py-1.5 text-left text-[12px] text-[#D4D4D8] hover:bg-[#18181E]"
                >
                  <span>
                    {c.name}
                    {c.admin1 ? `, ${c.admin1}` : ''}
                    {c.country ? ` · ${c.country}` : ''}
                  </span>
                  <span className="font-mono text-[10px] text-[#71717A]">
                    {c.latitude.toFixed(2)}, {c.longitude.toFixed(2)}
                  </span>
                </button>
              ))}
            </div>
          )}

          <div className="grid grid-cols-2 gap-2">
            <select
              value={weather.unit}
              onChange={(e) => setWeather({ ...weather, unit: e.target.value })}
              className={inputCls}
            >
              <option value="celsius">Celsius (°C, km/h)</option>
              <option value="fahrenheit">Fahrenheit (°F, mph)</option>
            </select>
            <input
              type="number"
              min={5}
              max={120}
              value={weather.refreshMinutes}
              onChange={(e) =>
                setWeather({
                  ...weather,
                  refreshMinutes: Math.max(5, Number(e.target.value) || 15),
                })
              }
              className={`${inputCls} font-mono`}
              title="Refresh interval in minutes"
            />
          </div>
          <p className="font-mono text-[11px] text-[#71717A]">
            Selected: {weather.city || 'Unset'} ({weather.latitude?.toFixed(2) ?? '—'},{' '}
            {weather.longitude?.toFixed(2) ?? '—'})
          </p>
        </section>
      </div>

      <section className="rounded-[12px] border border-[#222227] bg-[#111114] p-5">
        <div className="flex items-center gap-2">
          <Speaker className="h-4 w-4 text-[#D4D4D8]" />
          <div>
            <h3 className="text-[14px] font-medium text-[#F4F4F5]">
              Windows Audio Output Devices & Active Sessions
            </h3>
            <p className="text-[12px] text-[#71717A]">
              Tick favorite playback devices to cycle between them on 1-tap Output Switcher tiles.
            </p>
          </div>
        </div>

        <div className="mt-4 grid grid-cols-1 gap-4 md:grid-cols-2">
          <div className="space-y-1.5">
            <div className="text-[11px] font-medium text-[#71717A]">Playback Devices</div>
            {devices.map((dev) => {
              const isFav = favDevices.includes(dev.id);
              return (
                <div
                  key={dev.id}
                  className="flex items-center justify-between gap-2 rounded-lg border border-[#1E1E25] bg-[#0B0B0E] px-3 py-2 text-[12px]"
                >
                  <label className="flex min-w-0 cursor-pointer items-center gap-2">
                    <input
                      type="checkbox"
                      checked={isFav}
                      onChange={(e) => {
                        setFavDevices((prev) =>
                          e.target.checked
                            ? [...prev, dev.id]
                            : prev.filter((id) => id !== dev.id),
                        );
                      }}
                      className="accent-[#3B82F6]"
                    />
                    <span className="truncate text-[#E4E4E7]">{dev.name}</span>
                  </label>
                  {dev.isDefault ? (
                    <span className="shrink-0 font-mono text-[10px] text-emerald-400">ACTIVE</span>
                  ) : (
                    <button
                      type="button"
                      onClick={() =>
                        void switchAudioDevice({ deviceId: dev.id })
                          .then(() => onToast('ok', `Switched to ${dev.name}`))
                          .catch(() => {})
                      }
                      className="shrink-0 rounded border border-[#24242C] px-2 py-0.5 text-[10px] text-[#A1A1AA] hover:border-[#3B82F6] hover:text-white"
                    >
                      Use
                    </button>
                  )}
                </div>
              );
            })}
          </div>

          <div className="space-y-1.5">
            <div className="text-[11px] font-medium text-[#71717A]">
              Active Per-App Audio Sessions ({sessions.length})
            </div>
            {sessions.length === 0 ? (
              <div className="rounded-lg border border-[#1E1E25] bg-[#0B0B0E] px-3 py-4 text-center text-[12px] text-[#71717A]">
                Play audio in any Windows app to inspect its session here.
              </div>
            ) : (
              sessions.map((s) => (
                <div
                  key={`${s.processName}-${s.pid}`}
                  className="flex items-center justify-between rounded-lg border border-[#1E1E25] bg-[#0B0B0E] px-3 py-2 text-[12px]"
                >
                  <div className="flex min-w-0 items-center gap-2">
                    <span
                      className={`h-1.5 w-1.5 rounded-full ${
                        s.active ? 'bg-emerald-500' : 'bg-[#52525B]'
                      }`}
                    />
                    <span className="truncate font-medium text-[#E4E4E7]">{s.displayName}</span>
                    <span className="truncate font-mono text-[10px] text-[#71717A]">
                      {s.processName}
                    </span>
                  </div>
                  <span className="font-mono text-[11px] text-[#A1A1AA] tabular-nums">
                    {s.muted ? 'MUTE' : `${s.volume}%`}
                  </span>
                </div>
              ))
            )}
          </div>
        </div>
      </section>
    </div>
  );
}
