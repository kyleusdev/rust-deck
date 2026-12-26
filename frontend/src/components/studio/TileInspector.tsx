import { useEffect, useMemo, useRef, useState } from 'react';
import {
  ArrowDown,
  ArrowUp,
  FolderOpen,
  FolderPlus,
  Plus,
  Search,
  Trash2,
  Upload,
} from 'lucide-react';
import { deleteCustomIcon, pickFile, pickFolder, uploadCustomIcon } from '../../lib/api';
import { getTileIcon, ICON_NAMES } from '../../lib/icons';
import { KNOWN_VARIABLES } from '../../lib/variables';
import type {
  AiProviderConfigView,
  AudioDeviceInfo,
  AudioSessionInfo,
  DeckFolder,
  DeckProfile,
  MacroStep,
  TileActionConfig,
  TileConfig,
  TileKind,
} from '../../types/deck';

interface TileInspectorProps {
  tile: TileConfig;
  profile: DeckProfile;
  allProfiles: DeckProfile[];
  maxCols: number;
  maxRows: number;
  aiProviders: AiProviderConfigView[];
  audioDevices: AudioDeviceInfo[];
  audioSessions: AudioSessionInfo[];
  customIcons: string[];
  onCustomIconsChanged: (icons: string[]) => void;
  onChange: (mutator: (tile: TileConfig) => void) => void;
  onCreateFolderForTile: (tileId: string, name: string) => void;
  onEnterFolder: (folderId: string) => void;
  onDelete: () => void;
  onToast: (kind: 'ok' | 'err', text: string) => void;
}

const inputCls =
  'h-8 w-full rounded-md border border-[#24242C] bg-[#09090B] px-2.5 text-[12px] text-[#F4F4F5] placeholder:text-[#52525B] focus:border-[#3B82F6] focus:outline-none';

const textareaCls =
  'w-full rounded-md border border-[#24242C] bg-[#09090B] p-2.5 text-[12px] text-[#F4F4F5] placeholder:text-[#52525B] focus:border-[#3B82F6] focus:outline-none';

const ACCENT_PRESETS = [
  { name: 'None', value: '' },
  { name: 'Blue', value: '#3B82F6' },
  { name: 'Emerald', value: '#10B981' },
  { name: 'Crimson', value: '#E11D48' },
  { name: 'Amber', value: '#F59E0B' },
  { name: 'Violet', value: '#8B5CF6' },
  { name: 'Cyan', value: '#06B6D4' },
];

const QUICK_AI_PRESETS: Array<{ name: string; apply: (t: TileConfig) => void }> = [
  {
    name: 'Antigravity',
    apply: (t) => {
      t.kind = 'aiAgent';
      t.label = 'Antigravity';
      t.icon = 'bot';
      t.aiProviderId = 'antigravity';
    },
  },
  {
    name: 'Claude',
    apply: (t) => {
      t.kind = 'aiAgent';
      t.label = 'Claude';
      t.icon = 'sparkles';
      t.aiProviderId = 'claude';
    },
  },
  {
    name: 'ChatGPT',
    apply: (t) => {
      t.kind = 'action';
      t.label = 'ChatGPT';
      t.sublabel = 'Web';
      t.icon = 'message-square';
      t.action = { kind: 'OPEN_URL', url: 'https://chatgpt.com' };
    },
  },
  {
    name: 'Gemini',
    apply: (t) => {
      t.kind = 'aiAgent';
      t.label = 'Gemini';
      t.icon = 'sparkles';
      t.aiProviderId = 'gemini';
    },
  },
  {
    name: 'OpenCode',
    apply: (t) => {
      t.kind = 'aiAgent';
      t.label = 'OpenCode';
      t.icon = 'terminal';
      t.aiProviderId = 'opencode';
    },
  },
  {
    name: 'GitHub',
    apply: (t) => {
      t.kind = 'action';
      t.label = 'GitHub';
      t.sublabel = 'URL';
      t.icon = 'git-branch';
      t.action = { kind: 'OPEN_URL', url: 'https://github.com' };
    },
  },
  {
    name: 'Localhost',
    apply: (t) => {
      t.kind = 'action';
      t.label = 'Dev Server';
      t.sublabel = ':5173';
      t.icon = 'code';
      t.action = { kind: 'OPEN_URL', url: 'http://localhost:5173' };
    },
  },
];

export function TileInspector({
  tile,
  profile,
  allProfiles,
  maxCols,
  maxRows,
  aiProviders,
  audioDevices,
  audioSessions,
  customIcons,
  onCustomIconsChanged,
  onChange,
  onCreateFolderForTile,
  onEnterFolder,
  onDelete,
  onToast,
}: TileInspectorProps) {
  const [iconQuery, setIconQuery] = useState('');
  const [headersRaw, setHeadersRaw] = useState('');
  const [showVars, setShowVars] = useState(false);
  const fileUploadRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    const hdrs =
      tile.kind === 'http'
        ? tile.httpPoll?.headers ?? (tile.action?.kind === 'WEBHOOK' ? tile.action.headers : undefined)
        : tile.action?.kind === 'WEBHOOK'
          ? tile.action.headers
          : undefined;
    setHeadersRaw(hdrs && Object.keys(hdrs).length > 0 ? JSON.stringify(hdrs) : '');
  }, [tile.id, tile.kind, tile.action, tile.httpPoll]);

  const filteredIcons = useMemo(() => {
    const q = iconQuery.trim().toLowerCase();
    if (!q) return ICON_NAMES;
    return ICON_NAMES.filter((name) => name.includes(q));
  }, [iconQuery]);

  const PreviewIcon = getTileIcon(tile.icon);
  const foldersList: DeckFolder[] = Object.values(profile.folders ?? {});

  const handleKindChange = (kind: TileKind) => {
    onChange((t) => {
      t.kind = kind;
      if (kind === 'action' && !t.action) {
        t.action = { kind: 'HOTKEY', keys: ['F13'] };
      } else if (kind === 'folder') {
        t.icon = t.icon || 'folder-open';
        t.action = null;
        if (!t.folderId && foldersList[0]) t.folderId = foldersList[0].id;
      } else if (kind === 'volume') {
        t.volumeMode = t.volumeMode || 'master';
        t.orientation = t.orientation || (t.rowSpan > t.colSpan ? 'vertical' : 'horizontal');
        t.action = null;
      } else if (kind === 'system') {
        t.telemetryMode = t.telemetryMode || 'system';
        t.action = null;
      } else if (kind === 'aiAgent') {
        t.aiProviderId = t.aiProviderId || aiProviders[0]?.id || 'antigravity';
        t.icon = t.icon || 'bot';
        t.action = null;
      } else if (kind === 'clock') {
        t.clock24h = t.clock24h ?? true;
        t.showSeconds = t.showSeconds ?? false;
        t.action = null;
      } else if (kind === 'weather') {
        t.action = null;
      } else if (kind === 'http') {
        if (!t.action || t.action.kind !== 'WEBHOOK') {
          t.action = { kind: 'WEBHOOK', url: 'http://127.0.0.1:8787/api/health', method: 'GET' };
        }
        if (!t.httpPoll) {
          t.httpPoll = {
            url: 'http://127.0.0.1:8787/api/health',
            method: 'GET',
            intervalSeconds: 30,
            jsonPath: 'status',
          };
        }
      } else if (kind === 'media') {
        t.action = null;
      }
    });
  };

  const makeDefaultAction = (kind: TileActionConfig['kind']): TileActionConfig => {
    switch (kind) {
      case 'DISCORD_TOGGLE_MUTE':
        return { kind: 'DISCORD_TOGGLE_MUTE' };
      case 'DISCORD_TOGGLE_DEAFEN':
        return { kind: 'DISCORD_TOGGLE_DEAFEN' };
      case 'AUDIO_TOGGLE_MUTE':
        return { kind: 'AUDIO_TOGGLE_MUTE' };
      case 'AUDIO_SWITCH_DEVICE':
        return { kind: 'AUDIO_SWITCH_DEVICE', deviceId: null, cycle: true };
      case 'MEDIA_PLAY_PAUSE':
        return { kind: 'MEDIA_PLAY_PAUSE' };
      case 'MEDIA_NEXT':
        return { kind: 'MEDIA_NEXT' };
      case 'MEDIA_PREVIOUS':
        return { kind: 'MEDIA_PREVIOUS' };
      case 'HOTKEY':
        return { kind: 'HOTKEY', keys: ['F13'] };
      case 'LAUNCH':
        return { kind: 'LAUNCH', path: 'wt.exe', args: [] };
      case 'OPEN_URL':
        return { kind: 'OPEN_URL', url: 'https://' };
      case 'OPEN_WORKSPACE':
        return { kind: 'OPEN_WORKSPACE', path: '', ide: 'antigravity' };
      case 'AI_PROMPT':
        return {
          kind: 'AI_PROMPT',
          text: 'Fix all TypeScript and Rust compiler errors cleanly.',
          autoSubmit: true,
          restoreClipboard: true,
        };
      case 'RUN_SCRIPT':
        return { kind: 'RUN_SCRIPT', shell: 'powershell', script: "Write-Output 'Done'" };
      case 'SWITCH_PROFILE':
        return { kind: 'SWITCH_PROFILE', profileId: allProfiles[0]?.id ?? 'profile-default' };
      case 'SET_VARIABLE':
        return { kind: 'SET_VARIABLE', name: 'mode', value: 'focus' };
      case 'MULTI_ACTION':
        return {
          kind: 'MULTI_ACTION',
          steps: [
            {
              id: `step-${Date.now().toString(36)}`,
              enabled: true,
              delayMs: 0,
              action: { kind: 'HOTKEY', keys: ['F13'] },
            },
          ],
        };
      case 'WEBHOOK':
        return { kind: 'WEBHOOK', url: 'https://', method: 'POST', headers: {}, body: '' };
    }
  };

  const browseAndSetFile = async (onPicked: (path: string) => void) => {
    try {
      const res = await pickFile();
      if (res.path) onPicked(res.path);
    } catch (e) {
      onToast('err', e instanceof Error ? e.message : 'File picker only runs on localhost');
    }
  };

  const browseAndSetFolder = async (onPicked: (path: string) => void) => {
    try {
      const res = await pickFolder();
      if (res.path) onPicked(res.path);
    } catch (e) {
      onToast('err', e instanceof Error ? e.message : 'Folder picker only runs on localhost');
    }
  };

  const handleIconFileSelect = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = async () => {
      try {
        const res = await uploadCustomIcon(file.name, String(reader.result ?? ''));
        onCustomIconsChanged(res.icons);
        onChange((t) => {
          t.customIcon = res.name;
        });
        onToast('ok', `Uploaded icon ${res.name}`);
      } catch (err) {
        onToast('err', err instanceof Error ? err.message : 'Icon upload failed');
      }
    };
    reader.readAsDataURL(file);
    e.target.value = '';
  };

  const applyHeadersJson = (raw: string) => {
    setHeadersRaw(raw);
    let parsed: Record<string, string> = {};
    if (raw.trim()) {
      try {
        const obj = JSON.parse(raw);
        if (obj && typeof obj === 'object') parsed = obj;
      } catch {
        return;
      }
    }
    onChange((t) => {
      if (t.action?.kind === 'WEBHOOK') t.action.headers = parsed;
      if (t.httpPoll) t.httpPoll.headers = parsed;
    });
  };

  return (
    <div className="flex flex-col gap-4 pb-6">
      <div className="flex items-center justify-between gap-3 border-b border-[#1E1E25] pb-3">
        <div className="flex min-w-0 items-center gap-2.5">
          <div
            style={{
              backgroundColor: tile.bgColor || '#15151A',
              borderColor: tile.accentColor || '#262630',
            }}
            className="flex h-10 w-10 shrink-0 items-center justify-center rounded-lg border"
          >
            {tile.customIcon ? (
              <img
                src={`/api/icons/${encodeURIComponent(tile.customIcon)}`}
                alt=""
                className="h-5 w-5 object-contain"
              />
            ) : (
              <PreviewIcon
                style={tile.accentColor ? { color: tile.accentColor } : undefined}
                className="h-5 w-5 stroke-[1.5] text-[#E4E4E7]"
              />
            )}
          </div>
          <div className="min-w-0">
            <h2 className="truncate text-[13px] font-medium text-[#F4F4F5]">
              {tile.label || 'Untitled'}
            </h2>
            <p className="font-mono text-[10px] text-[#71717A]">
              {tile.kind} · ({tile.col},{tile.row}) · {tile.colSpan}×{tile.rowSpan}
            </p>
          </div>
        </div>
        <button
          type="button"
          onClick={onDelete}
          title="Delete tile"
          className="inline-flex h-7 items-center gap-1 rounded-md border border-[#24242C] px-2 text-[11px] text-[#A1A1AA] hover:border-[#E11D48]/60 hover:text-[#E11D48]"
        >
          <Trash2 className="h-3 w-3" />
          Remove
        </button>
      </div>

      <div>
        <div className="mb-1.5 text-[11px] font-medium text-[#71717A]">Quick AI & Dev Presets</div>
        <div className="flex flex-wrap gap-1">
          {QUICK_AI_PRESETS.map((preset) => (
            <button
              key={preset.name}
              type="button"
              onClick={() => onChange(preset.apply)}
              className="rounded border border-[#24242C] bg-[#141418] px-2 py-0.5 text-[11px] text-[#D4D4D8] transition-colors hover:border-[#3B82F6]/60 hover:text-white"
            >
              {preset.name}
            </button>
          ))}
        </div>
      </div>

      <div className="space-y-2.5 border-t border-[#1D1D24] pt-3">
        <Field label="Widget Type">
          <select
            value={tile.kind}
            onChange={(e) => handleKindChange(e.target.value as TileKind)}
            className={inputCls}
          >
            <option value="action">Action / Multi-Action Button</option>
            <option value="folder">Nested Folder</option>
            <option value="media">Now Playing (SMTC)</option>
            <option value="volume">Volume Fader (Master / App / Focused)</option>
            <option value="system">System & Game Telemetry</option>
            <option value="aiAgent">AI Agent Monitor</option>
            <option value="clock">Clock & Date</option>
            <option value="weather">Weather (Open-Meteo)</option>
            <option value="http">Custom HTTP / JSON Poller</option>
          </select>
        </Field>

        <div className="grid grid-cols-2 gap-2">
          <Field label="Label">
            <input
              type="text"
              value={tile.label}
              onChange={(e) => onChange((t) => (t.label = e.target.value))}
              className={inputCls}
            />
          </Field>
          <Field label="Sublabel">
            <input
              type="text"
              value={tile.sublabel ?? ''}
              onChange={(e) => onChange((t) => (t.sublabel = e.target.value || null))}
              placeholder="{audio.device}"
              className={inputCls}
            />
          </Field>
        </div>

        <div>
          <button
            type="button"
            onClick={() => setShowVars((v) => !v)}
            className="text-[11px] text-emerald-400/90 hover:text-emerald-300"
          >
            {showVars ? 'Hide variable chips' : '+ Insert live {variable} into sublabel'}
          </button>
          {showVars && (
            <div className="mt-1.5 flex flex-wrap gap-1">
              {KNOWN_VARIABLES.map((v) => (
                <button
                  key={v.key}
                  type="button"
                  onClick={() =>
                    onChange((t) => {
                      t.sublabel = `${t.sublabel ?? ''}{${v.key}}`;
                    })
                  }
                  className="var-chip rounded px-1.5 py-0.5 font-mono text-[10px]"
                  title={v.label}
                >
                  {`{${v.key}}`}
                </button>
              ))}
            </div>
          )}
        </div>

        <div className="grid grid-cols-4 gap-1.5">
          <Field label="Col">
            <input
              type="number"
              min={0}
              max={maxCols - 1}
              value={tile.col}
              onChange={(e) =>
                onChange(
                  (t) => (t.col = Math.max(0, Math.min(maxCols - 1, Number(e.target.value) || 0))),
                )
              }
              className={`${inputCls} px-2 font-mono`}
            />
          </Field>
          <Field label="Row">
            <input
              type="number"
              min={0}
              max={maxRows - 1}
              value={tile.row}
              onChange={(e) =>
                onChange(
                  (t) => (t.row = Math.max(0, Math.min(maxRows - 1, Number(e.target.value) || 0))),
                )
              }
              className={`${inputCls} px-2 font-mono`}
            />
          </Field>
          <Field label="Span W">
            <input
              type="number"
              min={1}
              max={maxCols - tile.col}
              value={tile.colSpan}
              onChange={(e) =>
                onChange(
                  (t) =>
                    (t.colSpan = Math.max(
                      1,
                      Math.min(maxCols - t.col, Number(e.target.value) || 1),
                    )),
                )
              }
              className={`${inputCls} px-2 font-mono`}
            />
          </Field>
          <Field label="Span H">
            <input
              type="number"
              min={1}
              max={maxRows - tile.row}
              value={tile.rowSpan}
              onChange={(e) =>
                onChange(
                  (t) =>
                    (t.rowSpan = Math.max(
                      1,
                      Math.min(maxRows - t.row, Number(e.target.value) || 1),
                    )),
                )
              }
              className={`${inputCls} px-2 font-mono`}
            />
          </Field>
        </div>
      </div>

      {tile.kind === 'folder' && (
        <div className="space-y-2.5 border-t border-[#1D1D24] pt-3">
          <Field label="Target Folder">
            <select
              value={tile.folderId ?? ''}
              onChange={(e) => onChange((t) => (t.folderId = e.target.value || null))}
              className={inputCls}
            >
              <option value="">Select folder…</option>
              {foldersList.map((f) => (
                <option key={f.id} value={f.id}>
                  {f.name} ({f.tiles.length} tiles)
                </option>
              ))}
            </select>
          </Field>
          <div className="flex gap-2">
            <button
              type="button"
              onClick={() => onCreateFolderForTile(tile.id, tile.label || 'New Folder')}
              className="inline-flex h-8 flex-1 items-center justify-center gap-1.5 rounded-md border border-[#262630] bg-[#16161C] text-[12px] text-[#E4E4E7] hover:border-[#3B82F6]"
            >
              <FolderPlus className="h-3.5 w-3.5" />
              Create Folder
            </button>
            {tile.folderId && (
              <button
                type="button"
                onClick={() => onEnterFolder(tile.folderId!)}
                className="inline-flex h-8 flex-1 items-center justify-center gap-1.5 rounded-md bg-[#F4F4F5] text-[12px] font-medium text-[#09090B]"
              >
                <FolderOpen className="h-3.5 w-3.5" />
                Edit Contents
              </button>
            )}
          </div>
        </div>
      )}

      {tile.kind === 'action' && (
        <div className="space-y-2.5 border-t border-[#1D1D24] pt-3">
          <Field label="Action">
            <select
              value={tile.action?.kind ?? 'HOTKEY'}
              onChange={(e) => {
                const next = makeDefaultAction(e.target.value as TileActionConfig['kind']);
                onChange((t) => {
                  t.action = next;
                });
              }}
              className={inputCls}
            >
              <optgroup label="AI & Developer">
                <option value="AI_PROMPT">AI Prompt / Snippet Injector</option>
                <option value="OPEN_WORKSPACE">Open Workspace (Antigravity / VS Code / WT)</option>
                <option value="RUN_SCRIPT">Run Silent Script (PowerShell / CMD)</option>
                <option value="MULTI_ACTION">Multi-Action Macro Sequence</option>
              </optgroup>
              <optgroup label="OS & Navigation">
                <option value="HOTKEY">Keyboard Hotkey (F1–F24 / Combo)</option>
                <option value="LAUNCH">Launch Application / File</option>
                <option value="OPEN_URL">Open URL in Browser</option>
                <option value="SWITCH_PROFILE">Switch Deck Profile</option>
                <option value="SET_VARIABLE">Set Variable</option>
                <option value="WEBHOOK">HTTP Webhook Trigger</option>
              </optgroup>
              <optgroup label="Discord, Audio & Media">
                <option value="DISCORD_TOGGLE_MUTE">Discord Toggle Mute</option>
                <option value="DISCORD_TOGGLE_DEAFEN">Discord Toggle Deafen</option>
                <option value="AUDIO_TOGGLE_MUTE">Master Audio Toggle Mute</option>
                <option value="AUDIO_SWITCH_DEVICE">Switch / Cycle Audio Output Device</option>
                <option value="MEDIA_PLAY_PAUSE">Media Play / Pause</option>
                <option value="MEDIA_NEXT">Media Next Track</option>
                <option value="MEDIA_PREVIOUS">Media Previous Track</option>
              </optgroup>
            </select>
          </Field>

          {tile.action && (
            <ActionFieldsEditor
              action={tile.action}
              allProfiles={allProfiles}
              audioDevices={audioDevices}
              headersRaw={headersRaw}
              onHeadersRawChange={applyHeadersJson}
              onBrowseFile={browseAndSetFile}
              onBrowseFolder={browseAndSetFolder}
              makeDefaultAction={makeDefaultAction}
              onUpdate={(mut) =>
                onChange((t) => {
                  if (t.action) mut(t.action);
                })
              }
              onReplace={(next) =>
                onChange((t) => {
                  t.action = next;
                })
              }
            />
          )}
        </div>
      )}

      {tile.kind === 'volume' && (
        <div className="space-y-2.5 border-t border-[#1D1D24] pt-3">
          <Field label="Volume Target Mode">
            <select
              value={tile.volumeMode ?? 'master'}
              onChange={(e) => onChange((t) => (t.volumeMode = e.target.value))}
              className={inputCls}
            >
              <option value="master">Master Windows Audio</option>
              <option value="focused">Focused Foreground App (Dynamic)</option>
              <option value="app">Specific App Process (WASAPI)</option>
            </select>
          </Field>

          {tile.volumeMode === 'app' && (
            <Field label="Process Name">
              <div className="space-y-1.5">
                <input
                  type="text"
                  value={tile.targetApp ?? ''}
                  onChange={(e) => onChange((t) => (t.targetApp = e.target.value))}
                  placeholder="Discord.exe"
                  className={`${inputCls} font-mono`}
                />
                {audioSessions.length > 0 && (
                  <div className="flex flex-wrap gap-1">
                    {audioSessions.map((sess) => (
                      <button
                        key={sess.processName}
                        type="button"
                        onClick={() =>
                          onChange((t) => {
                            t.targetApp = sess.processName;
                            t.label = sess.displayName;
                          })
                        }
                        className="rounded border border-[#24242C] bg-[#141418] px-2 py-0.5 font-mono text-[10px] text-[#A1A1AA] hover:border-emerald-500/60 hover:text-white"
                      >
                        {sess.processName}
                      </button>
                    ))}
                  </div>
                )}
              </div>
            </Field>
          )}

          <Field label="Orientation">
            <select
              value={tile.orientation ?? 'vertical'}
              onChange={(e) => onChange((t) => (t.orientation = e.target.value))}
              className={inputCls}
            >
              <option value="vertical">Vertical fader</option>
              <option value="horizontal">Horizontal bar</option>
            </select>
          </Field>
        </div>
      )}

      {tile.kind === 'system' && (
        <div className="space-y-2.5 border-t border-[#1D1D24] pt-3">
          <Field label="Telemetry Layout">
            <select
              value={tile.telemetryMode ?? 'system'}
              onChange={(e) => onChange((t) => (t.telemetryMode = e.target.value))}
              className={inputCls}
            >
              <option value="system">System (CPU, RAM, GPU, Net)</option>
              <option value="game">Game Performance HUD (GPU, VRAM, History)</option>
              <option value="compact">Compact CPU / RAM</option>
            </select>
          </Field>
        </div>
      )}

      {tile.kind === 'aiAgent' && (
        <div className="space-y-2.5 border-t border-[#1D1D24] pt-3">
          <Field label="AI Agent Provider">
            <select
              value={tile.aiProviderId ?? ''}
              onChange={(e) => {
                const id = e.target.value;
                const found = aiProviders.find((p) => p.id === id);
                onChange((t) => {
                  t.aiProviderId = id;
                  if (found) t.label = found.name;
                });
              }}
              className={inputCls}
            >
              {aiProviders.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name} ({p.kind})
                </option>
              ))}
            </select>
          </Field>
        </div>
      )}

      {tile.kind === 'clock' && (
        <div className="space-y-2 border-t border-[#1D1D24] pt-3 text-[12px]">
          <label className="flex items-center justify-between">
            <span className="text-[#A1A1AA]">24-hour clock</span>
            <input
              type="checkbox"
              checked={tile.clock24h !== false}
              onChange={(e) => onChange((t) => (t.clock24h = e.target.checked))}
              className="accent-[#3B82F6]"
            />
          </label>
          <label className="flex items-center justify-between">
            <span className="text-[#A1A1AA]">Show seconds</span>
            <input
              type="checkbox"
              checked={Boolean(tile.showSeconds)}
              onChange={(e) => onChange((t) => (t.showSeconds = e.target.checked))}
              className="accent-[#3B82F6]"
            />
          </label>
        </div>
      )}

      {tile.kind === 'http' && (
        <div className="space-y-2.5 border-t border-[#1D1D24] pt-3">
          <Field label="Endpoint URL">
            <input
              type="text"
              value={tile.httpPoll?.url ?? ''}
              onChange={(e) => {
                const url = e.target.value;
                onChange((t) => {
                  t.httpPoll = {
                    url,
                    method: t.httpPoll?.method ?? 'GET',
                    headers: t.httpPoll?.headers ?? {},
                    intervalSeconds: t.httpPoll?.intervalSeconds ?? 30,
                    jsonPath: t.httpPoll?.jsonPath ?? null,
                    prefix: t.httpPoll?.prefix ?? null,
                    unit: t.httpPoll?.unit ?? null,
                  };
                  if (t.action?.kind === 'WEBHOOK') t.action.url = url;
                });
              }}
              className={`${inputCls} font-mono`}
            />
          </Field>
          <div className="grid grid-cols-2 gap-2">
            <Field label="JSON Path">
              <input
                type="text"
                value={tile.httpPoll?.jsonPath ?? ''}
                onChange={(e) =>
                  onChange((t) => {
                    if (t.httpPoll) t.httpPoll.jsonPath = e.target.value || null;
                  })
                }
                placeholder="data.remaining"
                className={`${inputCls} font-mono`}
              />
            </Field>
            <Field label="Poll (sec)">
              <input
                type="number"
                min={5}
                value={tile.httpPoll?.intervalSeconds ?? 30}
                onChange={(e) =>
                  onChange((t) => {
                    if (t.httpPoll) {
                      t.httpPoll.intervalSeconds = Math.max(5, Number(e.target.value) || 30);
                    }
                  })
                }
                className={`${inputCls} font-mono`}
              />
            </Field>
          </div>
          <div className="grid grid-cols-2 gap-2">
            <Field label="Prefix">
              <input
                type="text"
                value={tile.httpPoll?.prefix ?? ''}
                onChange={(e) =>
                  onChange((t) => {
                    if (t.httpPoll) t.httpPoll.prefix = e.target.value || null;
                  })
                }
                className={inputCls}
              />
            </Field>
            <Field label="Unit">
              <input
                type="text"
                value={tile.httpPoll?.unit ?? ''}
                onChange={(e) =>
                  onChange((t) => {
                    if (t.httpPoll) t.httpPoll.unit = e.target.value || null;
                  })
                }
                className={inputCls}
              />
            </Field>
          </div>
          <Field label="Headers JSON">
            <input
              type="text"
              value={headersRaw}
              onChange={(e) => applyHeadersJson(e.target.value)}
              placeholder='{"Authorization":"Bearer ..."}'
              className={`${inputCls} font-mono text-[11px]`}
            />
          </Field>
        </div>
      )}

      {tile.kind === 'action' && (
        <div className="space-y-2 border-t border-[#1D1D24] pt-3">
          <div className="flex items-center justify-between">
            <span className="text-[11px] font-medium text-[#A1A1AA]">Dynamic Variable State</span>
            {tile.condition ? (
              <button
                type="button"
                onClick={() => onChange((t) => (t.condition = null))}
                className="text-[11px] text-[#71717A] hover:text-[#E11D48]"
              >
                Clear
              </button>
            ) : (
              <button
                type="button"
                onClick={() =>
                  onChange(
                    (t) =>
                      (t.condition = {
                        variable: 'sys.cpu',
                        operator: 'gt',
                        value: '80',
                        alertStyle: true,
                      }),
                  )
                }
                className="text-[11px] text-sky-400 hover:text-sky-300"
              >
                + Add Rule
              </button>
            )}
          </div>
          {tile.condition && (
            <div className="space-y-2 rounded-lg border border-[#202028] bg-[#0B0B0E] p-2.5">
              <div className="grid grid-cols-3 gap-1.5">
                <input
                  type="text"
                  value={tile.condition.variable}
                  onChange={(e) =>
                    onChange((t) => {
                      if (t.condition) t.condition.variable = e.target.value;
                    })
                  }
                  placeholder="sys.cpu"
                  className={`${inputCls} px-2 font-mono text-[11px]`}
                />
                <select
                  value={tile.condition.operator}
                  onChange={(e) =>
                    onChange((t) => {
                      if (t.condition) t.condition.operator = e.target.value;
                    })
                  }
                  className={`${inputCls} px-1.5 text-[11px]`}
                >
                  <option value="truthy">truthy</option>
                  <option value="eq">==</option>
                  <option value="neq">!=</option>
                  <option value="gt">&gt;</option>
                  <option value="lt">&lt;</option>
                  <option value="contains">contains</option>
                </select>
                <input
                  type="text"
                  value={tile.condition.value}
                  onChange={(e) =>
                    onChange((t) => {
                      if (t.condition) t.condition.value = e.target.value;
                    })
                  }
                  placeholder="value"
                  className={`${inputCls} px-2 font-mono text-[11px]`}
                />
              </div>
              <label className="flex items-center justify-between text-[11px] text-[#A1A1AA]">
                <span>Crimson alert highlight when matched</span>
                <input
                  type="checkbox"
                  checked={tile.condition.alertStyle}
                  onChange={(e) =>
                    onChange((t) => {
                      if (t.condition) t.condition.alertStyle = e.target.checked;
                    })
                  }
                  className="accent-[#E11D48]"
                />
              </label>
            </div>
          )}
        </div>
      )}

      <div className="space-y-3 border-t border-[#1D1D24] pt-3">
        <div>
          <span className="mb-1.5 block text-[11px] font-medium text-[#A1A1AA]">Accent Color</span>
          <div className="flex items-center gap-1.5">
            {ACCENT_PRESETS.map((c) => {
              const active = (tile.accentColor ?? '') === c.value;
              return (
                <button
                  key={c.name}
                  type="button"
                  title={c.name}
                  onClick={() => onChange((t) => (t.accentColor = c.value || null))}
                  className={`h-6 w-6 rounded-full border transition-transform ${
                    active ? 'scale-110 border-white' : 'border-[#2E2E38]'
                  }`}
                  style={{ backgroundColor: c.value || '#18181D' }}
                />
              );
            })}
          </div>
        </div>

        {(tile.kind === 'action' ||
          tile.kind === 'folder' ||
          tile.kind === 'http' ||
          tile.kind === 'aiAgent') && (
          <div className="space-y-2">
            <div className="flex items-center justify-between">
              <span className="text-[11px] font-medium text-[#A1A1AA]">Icon</span>
              <div className="flex items-center gap-1.5">
                <input
                  ref={fileUploadRef}
                  type="file"
                  accept=".svg,.png,.webp,image/svg+xml,image/png,image/webp"
                  onChange={handleIconFileSelect}
                  className="hidden"
                />
                <button
                  type="button"
                  onClick={() => fileUploadRef.current?.click()}
                  className="inline-flex items-center gap-1 rounded border border-[#24242C] bg-[#141418] px-2 py-0.5 text-[10px] text-[#D4D4D8] hover:border-[#3B82F6]"
                >
                  <Upload className="h-2.5 w-2.5" />
                  Upload SVG/PNG
                </button>
              </div>
            </div>

            {customIcons.length > 0 && (
              <div className="flex flex-wrap gap-1.5 rounded-md border border-[#1E1E25] bg-[#0B0B0E] p-1.5">
                {customIcons.map((fname) => {
                  const active = tile.customIcon === fname;
                  return (
                    <div key={fname} className="group relative">
                      <button
                        type="button"
                        title={fname}
                        onClick={() =>
                          onChange((t) => {
                            t.customIcon = fname;
                          })
                        }
                        className={`flex h-8 w-8 items-center justify-center rounded border ${
                          active ? 'border-[#3B82F6] bg-[#1A1A24]' : 'border-[#24242C] bg-[#111114]'
                        }`}
                      >
                        <img
                          src={`/api/icons/${encodeURIComponent(fname)}`}
                          alt={fname}
                          className="h-5 w-5 object-contain"
                        />
                      </button>
                      <button
                        type="button"
                        title="Delete custom icon"
                        onClick={async () => {
                          try {
                            const res = await deleteCustomIcon(fname);
                            onCustomIconsChanged(res.icons);
                            if (tile.customIcon === fname) {
                              onChange((t) => (t.customIcon = null));
                            }
                          } catch {
                            // ignore
                          }
                        }}
                        className="absolute -top-1 -right-1 hidden h-3.5 w-3.5 items-center justify-center rounded-full bg-[#E11D48] text-[9px] text-white group-hover:flex"
                      >
                        ×
                      </button>
                    </div>
                  );
                })}
              </div>
            )}

            <div className="relative">
              <Search className="pointer-events-none absolute top-2 left-2.5 h-3.5 w-3.5 text-[#52525B]" />
              <input
                type="text"
                value={iconQuery}
                onChange={(e) => setIconQuery(e.target.value)}
                placeholder="Search icons…"
                className={`${inputCls} pl-8`}
              />
            </div>

            <div className="grid max-h-36 grid-cols-7 gap-1 overflow-y-auto pr-1">
              {filteredIcons.map((name) => {
                const Icon = getTileIcon(name);
                const active = !tile.customIcon && tile.icon === name;
                return (
                  <button
                    key={name}
                    type="button"
                    title={name}
                    onClick={() =>
                      onChange((t) => {
                        t.icon = name;
                        t.customIcon = null;
                      })
                    }
                    className={`flex h-8 w-8 items-center justify-center rounded border transition-colors ${
                      active
                        ? 'border-[#F4F4F5] bg-[#1E1E28] text-[#F4F4F5]'
                        : 'border-[#202028] bg-[#09090B] text-[#71717A] hover:text-[#D4D4D8]'
                    }`}
                  >
                    <Icon className="h-3.5 w-3.5 stroke-[1.6]" />
                  </button>
                );
              })}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}

interface ActionFieldsEditorProps {
  action: TileActionConfig;
  allProfiles: DeckProfile[];
  audioDevices: AudioDeviceInfo[];
  headersRaw: string;
  onHeadersRawChange: (raw: string) => void;
  onBrowseFile: (cb: (p: string) => void) => Promise<void>;
  onBrowseFolder: (cb: (p: string) => void) => Promise<void>;
  makeDefaultAction: (kind: TileActionConfig['kind']) => TileActionConfig;
  onUpdate: (mutator: (action: TileActionConfig) => void) => void;
  onReplace: (action: TileActionConfig) => void;
}

function ActionFieldsEditor({
  action,
  allProfiles,
  audioDevices,
  headersRaw,
  onHeadersRawChange,
  onBrowseFile,
  onBrowseFolder,
  makeDefaultAction,
  onUpdate,
  onReplace,
}: ActionFieldsEditorProps) {
  switch (action.kind) {
    case 'HOTKEY':
      return (
        <Field label="Keys (separated by +)">
          <input
            type="text"
            value={action.keys.join('+')}
            onChange={(e) => {
              const keys = e.target.value
                .split(/[+,]/)
                .map((k) => k.trim())
                .filter(Boolean);
              onReplace({ kind: 'HOTKEY', keys });
            }}
            placeholder="Ctrl+Shift+M or F13"
            className={`${inputCls} font-mono`}
          />
        </Field>
      );

    case 'LAUNCH':
      return (
        <>
          <Field label="Executable or File">
            <div className="flex gap-1.5">
              <input
                type="text"
                value={action.path}
                onChange={(e) =>
                  onUpdate((a) => {
                    if (a.kind === 'LAUNCH') a.path = e.target.value;
                  })
                }
                placeholder="C:\Program Files\App\app.exe"
                className={`${inputCls} font-mono text-[11px]`}
              />
              <button
                type="button"
                onClick={() =>
                  void onBrowseFile((p) =>
                    onUpdate((a) => {
                      if (a.kind === 'LAUNCH') a.path = p;
                    }),
                  )
                }
                className="h-8 shrink-0 rounded-md border border-[#262630] bg-[#16161C] px-2.5 text-[11px] text-[#E4E4E7] hover:border-[#3B82F6]"
              >
                Browse…
              </button>
            </div>
          </Field>
          <Field label="Arguments (space-separated)">
            <input
              type="text"
              value={(action.args ?? []).join(' ')}
              onChange={(e) => {
                const args = e.target.value
                  .split(' ')
                  .map((s) => s.trim())
                  .filter(Boolean);
                onUpdate((a) => {
                  if (a.kind === 'LAUNCH') a.args = args;
                });
              }}
              placeholder="Optional"
              className={`${inputCls} font-mono text-[11px]`}
            />
          </Field>
        </>
      );

    case 'OPEN_URL':
      return (
        <Field label="URL">
          <input
            type="text"
            value={action.url}
            onChange={(e) => onReplace({ kind: 'OPEN_URL', url: e.target.value })}
            placeholder="https://github.com"
            className={`${inputCls} font-mono`}
          />
        </Field>
      );

    case 'OPEN_WORKSPACE':
      return (
        <>
          <Field label="Workspace Directory">
            <div className="flex gap-1.5">
              <input
                type="text"
                value={action.path}
                onChange={(e) =>
                  onUpdate((a) => {
                    if (a.kind === 'OPEN_WORKSPACE') a.path = e.target.value;
                  })
                }
                placeholder="E:\projects\my-app"
                className={`${inputCls} font-mono text-[11px]`}
              />
              <button
                type="button"
                onClick={() =>
                  void onBrowseFolder((p) =>
                    onUpdate((a) => {
                      if (a.kind === 'OPEN_WORKSPACE') a.path = p;
                    }),
                  )
                }
                className="h-8 shrink-0 rounded-md border border-[#262630] bg-[#16161C] px-2.5 text-[11px] text-[#E4E4E7] hover:border-[#3B82F6]"
              >
                Browse…
              </button>
            </div>
          </Field>
          <Field label="Open With">
            <select
              value={action.ide ?? 'antigravity'}
              onChange={(e) =>
                onUpdate((a) => {
                  if (a.kind === 'OPEN_WORKSPACE') a.ide = e.target.value;
                })
              }
              className={inputCls}
            >
              <option value="antigravity">Antigravity</option>
              <option value="vscode">VS Code</option>
              <option value="cursor">Cursor</option>
              <option value="terminal">Windows Terminal (wt -d)</option>
              <option value="explorer">Windows Explorer</option>
            </select>
          </Field>
        </>
      );

    case 'AI_PROMPT':
      return (
        <>
          <Field label="Prompt Template">
            <textarea
              rows={3}
              value={action.text}
              onChange={(e) =>
                onUpdate((a) => {
                  if (a.kind === 'AI_PROMPT') a.text = e.target.value;
                })
              }
              placeholder="Write a concise commit message for this diff"
              className={textareaCls}
            />
          </Field>
          <label className="flex items-center justify-between text-[12px] text-[#A1A1AA]">
            <span>Auto-submit (press Enter after paste)</span>
            <input
              type="checkbox"
              checked={Boolean(action.autoSubmit)}
              onChange={(e) =>
                onUpdate((a) => {
                  if (a.kind === 'AI_PROMPT') a.autoSubmit = e.target.checked;
                })
              }
              className="accent-[#3B82F6]"
            />
          </label>
          <label className="flex items-center justify-between text-[12px] text-[#A1A1AA]">
            <span>Restore previous clipboard after 150ms</span>
            <input
              type="checkbox"
              checked={action.restoreClipboard !== false}
              onChange={(e) =>
                onUpdate((a) => {
                  if (a.kind === 'AI_PROMPT') a.restoreClipboard = e.target.checked;
                })
              }
              className="accent-[#3B82F6]"
            />
          </label>
        </>
      );

    case 'RUN_SCRIPT':
      return (
        <>
          <Field label="Shell">
            <select
              value={action.shell ?? 'powershell'}
              onChange={(e) =>
                onUpdate((a) => {
                  if (a.kind === 'RUN_SCRIPT') a.shell = e.target.value;
                })
              }
              className={inputCls}
            >
              <option value="powershell">PowerShell (Hidden)</option>
              <option value="cmd">Command Prompt (Hidden)</option>
            </select>
          </Field>
          <Field label="Script / Command">
            <textarea
              rows={3}
              value={action.script}
              onChange={(e) =>
                onUpdate((a) => {
                  if (a.kind === 'RUN_SCRIPT') a.script = e.target.value;
                })
              }
              placeholder="git status --short"
              className={`${textareaCls} font-mono text-[11px]`}
            />
          </Field>
        </>
      );

    case 'AUDIO_SWITCH_DEVICE':
      return (
        <Field label="Output Device">
          <select
            value={action.cycle ? '__cycle__' : action.deviceId ?? ''}
            onChange={(e) => {
              if (e.target.value === '__cycle__') {
                onReplace({ kind: 'AUDIO_SWITCH_DEVICE', deviceId: null, cycle: true });
              } else {
                onReplace({ kind: 'AUDIO_SWITCH_DEVICE', deviceId: e.target.value, cycle: false });
              }
            }}
            className={inputCls}
          >
            <option value="__cycle__">Cycle Through Favorite / Active Devices</option>
            {audioDevices.map((d) => (
              <option key={d.id} value={d.id}>
                {d.name} {d.isDefault ? '(Current)' : ''}
              </option>
            ))}
          </select>
        </Field>
      );

    case 'SWITCH_PROFILE':
      return (
        <Field label="Target Profile">
          <select
            value={action.profileId}
            onChange={(e) => onReplace({ kind: 'SWITCH_PROFILE', profileId: e.target.value })}
            className={inputCls}
          >
            {allProfiles.map((p) => (
              <option key={p.id} value={p.id}>
                {p.name}
              </option>
            ))}
          </select>
        </Field>
      );

    case 'SET_VARIABLE':
      return (
        <div className="grid grid-cols-2 gap-2">
          <Field label="Variable Name">
            <input
              type="text"
              value={action.name}
              onChange={(e) =>
                onUpdate((a) => {
                  if (a.kind === 'SET_VARIABLE') a.name = e.target.value;
                })
              }
              className={`${inputCls} font-mono`}
            />
          </Field>
          <Field label="Value">
            <input
              type="text"
              value={action.value}
              onChange={(e) =>
                onUpdate((a) => {
                  if (a.kind === 'SET_VARIABLE') a.value = e.target.value;
                })
              }
              className={`${inputCls} font-mono`}
            />
          </Field>
        </div>
      );

    case 'WEBHOOK':
      return (
        <>
          <Field label="Webhook URL">
            <input
              type="text"
              value={action.url}
              onChange={(e) =>
                onUpdate((a) => {
                  if (a.kind === 'WEBHOOK') a.url = e.target.value;
                })
              }
              className={`${inputCls} font-mono text-[11px]`}
            />
          </Field>
          <div className="grid grid-cols-2 gap-2">
            <Field label="Method">
              <select
                value={action.method ?? 'POST'}
                onChange={(e) =>
                  onUpdate((a) => {
                    if (a.kind === 'WEBHOOK') a.method = e.target.value;
                  })
                }
                className={inputCls}
              >
                <option value="POST">POST</option>
                <option value="GET">GET</option>
                <option value="PUT">PUT</option>
                <option value="DELETE">DELETE</option>
              </select>
            </Field>
            <Field label="Headers JSON">
              <input
                type="text"
                value={headersRaw}
                onChange={(e) => onHeadersRawChange(e.target.value)}
                placeholder='{"Authorization":"..."}'
                className={`${inputCls} font-mono text-[11px]`}
              />
            </Field>
          </div>
          <Field label="Body">
            <input
              type="text"
              value={action.body ?? ''}
              onChange={(e) =>
                onUpdate((a) => {
                  if (a.kind === 'WEBHOOK') a.body = e.target.value || null;
                })
              }
              className={`${inputCls} font-mono text-[11px]`}
            />
          </Field>
        </>
      );

    case 'MULTI_ACTION': {
      const steps = action.steps ?? [];
      const setSteps = (next: MacroStep[]) => onReplace({ kind: 'MULTI_ACTION', steps: next });
      return (
        <div className="space-y-2">
          <div className="flex items-center justify-between">
            <span className="text-[11px] font-medium text-[#A1A1AA]">
              Sequence Steps ({steps.length})
            </span>
            <button
              type="button"
              onClick={() =>
                setSteps([
                  ...steps,
                  {
                    id: `step-${Date.now().toString(36)}-${steps.length}`,
                    enabled: true,
                    delayMs: 100,
                    action: { kind: 'HOTKEY', keys: ['F13'] },
                  },
                ])
              }
              className="inline-flex items-center gap-1 rounded border border-[#262630] bg-[#16161C] px-2 py-0.5 text-[11px] text-[#E4E4E7] hover:border-[#3B82F6]"
            >
              <Plus className="h-3 w-3" />
              Add Step
            </button>
          </div>

          <div className="space-y-2">
            {steps.map((step, idx) => (
              <div
                key={step.id}
                className="space-y-1.5 rounded-lg border border-[#202028] bg-[#0B0B0E] p-2"
              >
                <div className="flex items-center justify-between gap-1">
                  <span className="font-mono text-[10px] text-[#71717A]">#{idx + 1}</span>
                  <div className="flex items-center gap-1">
                    <label className="flex items-center gap-1 text-[10px] text-[#71717A]">
                      Delay
                      <input
                        type="number"
                        min={0}
                        max={30000}
                        step={50}
                        value={step.delayMs}
                        onChange={(e) => {
                          const copy = structuredClone(steps);
                          copy[idx].delayMs = Math.max(0, Number(e.target.value) || 0);
                          setSteps(copy);
                        }}
                        className="h-6 w-14 rounded border border-[#24242C] bg-[#09090B] px-1 font-mono text-[10px] text-[#F4F4F5]"
                      />
                      ms
                    </label>
                    <button
                      type="button"
                      disabled={idx === 0}
                      onClick={() => {
                        const copy = structuredClone(steps);
                        [copy[idx - 1], copy[idx]] = [copy[idx], copy[idx - 1]];
                        setSteps(copy);
                      }}
                      className="rounded p-1 text-[#71717A] hover:text-white disabled:opacity-30"
                    >
                      <ArrowUp className="h-3 w-3" />
                    </button>
                    <button
                      type="button"
                      disabled={idx === steps.length - 1}
                      onClick={() => {
                        const copy = structuredClone(steps);
                        [copy[idx + 1], copy[idx]] = [copy[idx], copy[idx + 1]];
                        setSteps(copy);
                      }}
                      className="rounded p-1 text-[#71717A] hover:text-white disabled:opacity-30"
                    >
                      <ArrowDown className="h-3 w-3" />
                    </button>
                    <button
                      type="button"
                      onClick={() => setSteps(steps.filter((_, i) => i !== idx))}
                      className="rounded p-1 text-[#71717A] hover:text-[#E11D48]"
                    >
                      <Trash2 className="h-3 w-3" />
                    </button>
                  </div>
                </div>

                <select
                  value={step.action.kind}
                  onChange={(e) => {
                    const copy = structuredClone(steps);
                    copy[idx].action = makeDefaultAction(
                      e.target.value as TileActionConfig['kind'],
                    );
                    setSteps(copy);
                  }}
                  className="h-7 w-full rounded border border-[#24242C] bg-[#09090B] px-2 text-[11px] text-[#F4F4F5]"
                >
                  <option value="HOTKEY">Hotkey</option>
                  <option value="LAUNCH">Launch App</option>
                  <option value="OPEN_WORKSPACE">Open Workspace</option>
                  <option value="OPEN_URL">Open URL</option>
                  <option value="AI_PROMPT">AI Prompt</option>
                  <option value="RUN_SCRIPT">Run Script</option>
                  <option value="DISCORD_TOGGLE_MUTE">Discord Mute</option>
                  <option value="DISCORD_TOGGLE_DEAFEN">Discord Deafen</option>
                  <option value="AUDIO_TOGGLE_MUTE">Audio Mute</option>
                  <option value="AUDIO_SWITCH_DEVICE">Switch Audio Device</option>
                  <option value="WEBHOOK">Webhook</option>
                </select>

                {step.action.kind === 'HOTKEY' && (
                  <input
                    type="text"
                    value={step.action.keys.join('+')}
                    onChange={(e) => {
                      const copy = structuredClone(steps);
                      copy[idx].action = {
                        kind: 'HOTKEY',
                        keys: e.target.value
                          .split(/[+,]/)
                          .map((k) => k.trim())
                          .filter(Boolean),
                      };
                      setSteps(copy);
                    }}
                    placeholder="Ctrl+Shift+M"
                    className="h-7 w-full rounded border border-[#24242C] bg-[#09090B] px-2 font-mono text-[11px] text-[#F4F4F5]"
                  />
                )}
                {step.action.kind === 'LAUNCH' && (
                  <input
                    type="text"
                    value={step.action.path}
                    onChange={(e) => {
                      const copy = structuredClone(steps);
                      copy[idx].action = { kind: 'LAUNCH', path: e.target.value, args: [] };
                      setSteps(copy);
                    }}
                    placeholder="wt.exe"
                    className="h-7 w-full rounded border border-[#24242C] bg-[#09090B] px-2 font-mono text-[11px] text-[#F4F4F5]"
                  />
                )}
                {step.action.kind === 'OPEN_URL' && (
                  <input
                    type="text"
                    value={step.action.url}
                    onChange={(e) => {
                      const copy = structuredClone(steps);
                      copy[idx].action = { kind: 'OPEN_URL', url: e.target.value };
                      setSteps(copy);
                    }}
                    placeholder="https://..."
                    className="h-7 w-full rounded border border-[#24242C] bg-[#09090B] px-2 font-mono text-[11px] text-[#F4F4F5]"
                  />
                )}
                {step.action.kind === 'OPEN_WORKSPACE' && (
                  <input
                    type="text"
                    value={step.action.path}
                    onChange={(e) => {
                      const copy = structuredClone(steps);
                      copy[idx].action = {
                        kind: 'OPEN_WORKSPACE',
                        path: e.target.value,
                        ide: step.action.kind === 'OPEN_WORKSPACE' ? step.action.ide : 'antigravity',
                      };
                      setSteps(copy);
                    }}
                    placeholder="E:\projects\repo"
                    className="h-7 w-full rounded border border-[#24242C] bg-[#09090B] px-2 font-mono text-[11px] text-[#F4F4F5]"
                  />
                )}
                {step.action.kind === 'AI_PROMPT' && (
                  <input
                    type="text"
                    value={step.action.text}
                    onChange={(e) => {
                      const copy = structuredClone(steps);
                      copy[idx].action = {
                        kind: 'AI_PROMPT',
                        text: e.target.value,
                        autoSubmit: true,
                        restoreClipboard: true,
                      };
                      setSteps(copy);
                    }}
                    placeholder="Prompt text…"
                    className="h-7 w-full rounded border border-[#24242C] bg-[#09090B] px-2 text-[11px] text-[#F4F4F5]"
                  />
                )}
                {step.action.kind === 'RUN_SCRIPT' && (
                  <input
                    type="text"
                    value={step.action.script}
                    onChange={(e) => {
                      const copy = structuredClone(steps);
                      copy[idx].action = {
                        kind: 'RUN_SCRIPT',
                        shell: 'powershell',
                        script: e.target.value,
                      };
                      setSteps(copy);
                    }}
                    placeholder="PowerShell command…"
                    className="h-7 w-full rounded border border-[#24242C] bg-[#09090B] px-2 font-mono text-[11px] text-[#F4F4F5]"
                  />
                )}
                {step.action.kind === 'WEBHOOK' && (
                  <input
                    type="text"
                    value={step.action.url}
                    onChange={(e) => {
                      const copy = structuredClone(steps);
                      copy[idx].action = { kind: 'WEBHOOK', url: e.target.value, method: 'POST' };
                      setSteps(copy);
                    }}
                    placeholder="https://..."
                    className="h-7 w-full rounded border border-[#24242C] bg-[#09090B] px-2 font-mono text-[11px] text-[#F4F4F5]"
                  />
                )}
              </div>
            ))}
          </div>
        </div>
      );
    }

    default:
      return null;
  }
}

function Field({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div className="flex flex-col gap-1">
      <label className="text-[11px] text-[#8B8B96]">{label}</label>
      {children}
    </div>
  );
}
