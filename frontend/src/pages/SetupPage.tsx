import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  ArrowLeft,
  Braces,
  Check,
  ChevronRight,
  Copy,
  Download,
  Folder,
  FolderPlus,
  GripVertical,
  Layers,
  LayoutGrid,
  Plus,
  QrCode,
  RotateCcw,
  Save,
  Settings,
  Sliders,
  Trash2,
  Upload,
} from 'lucide-react';
import { IntegrationsPanel } from '../components/studio/IntegrationsPanel';
import { TileInspector } from '../components/studio/TileInspector';
import {
  deleteCustomVariable,
  exportBackup,
  getLayout,
  getSetupInfo,
  importBackup,
  resetLayout,
  saveLayout,
  setCustomVariable,
  updateSetupConfig,
} from '../lib/api';
import { getTileIcon } from '../lib/icons';
import { useDeckStore } from '../store/useDeckStore';
import type { DeckLayout, SetupInfo, TileConfig } from '../types/deck';

interface SetupPageProps {
  onNavigateDeck: () => void;
}

type StudioSection = 'editor' | 'profiles' | 'integrations' | 'pairing' | 'settings';

const AUTO_SWITCH_SUGGESTIONS = [
  'Antigravity.exe',
  'Code.exe',
  'WindowsTerminal.exe',
  'Cursor.exe',
  'cs2.exe',
  'FortniteClient-Win64-Shipping.exe',
  'VALORANT-Win64-Shipping.exe',
  'obs64.exe',
  'Spotify.exe',
];

export function SetupPage({ onNavigateDeck }: SetupPageProps) {
  const connect = useDeckStore((s) => s.connect);
  const storeLayout = useDeckStore((s) => s.layout);
  const liveVariables = useDeckStore((s) => s.variables);
  const liveAudioDevices = useDeckStore((s) => s.audioDevices);
  const liveAudioSessions = useDeckStore((s) => s.audioSessions);
  const focusedProcess = useDeckStore((s) => s.focusedProcess);
  const setLayoutLocal = useDeckStore((s) => s.setLayoutLocal);

  const [section, setSection] = useState<StudioSection>('editor');
  const [info, setInfo] = useState<SetupInfo | null>(null);
  const [layout, setLayout] = useState<DeckLayout | null>(() =>
    storeLayout ? structuredClone(storeLayout) : null,
  );
  const [activeProfileId, setActiveProfileId] = useState<string>(
    () => storeLayout?.activeProfileId ?? 'profile-default',
  );
  const [activePageIdx, setActivePageIdx] = useState(0);
  const [activeFolderId, setActiveFolderId] = useState<string | null>(null);
  const [selectedTileId, setSelectedTileId] = useState<string | null>(
    () => storeLayout?.profiles[0]?.pages[0]?.tiles[0]?.id ?? null,
  );
  const [dirty, setDirty] = useState(false);

  // Drag-and-drop canvas state
  const [draggedTileId, setDraggedTileId] = useState<string | null>(null);
  const [dragOverCell, setDragOverCell] = useState<string | null>(null);

  // Settings / Backup / Variables state
  const [pinInput, setPinInput] = useState('');
  const [portInput, setPortInput] = useState('8787');
  const [autostart, setAutostart] = useState(false);
  const [customIcons, setCustomIcons] = useState<string[]>([]);
  const [newVarName, setNewVarName] = useState('');
  const [newVarVal, setNewVarVal] = useState('');
  const [newProcessRule, setNewProcessRule] = useState('');
  const [savingLayout, setSavingLayout] = useState(false);
  const [savingSettings, setSavingSettings] = useState(false);
  const [copiedKey, setCopiedKey] = useState<string | null>(null);
  const [toast, setToast] = useState<{ kind: 'ok' | 'err'; text: string } | null>(null);
  const importInputRef = useRef<HTMLInputElement | null>(null);

  const showToast = useCallback((kind: 'ok' | 'err', text: string) => {
    setToast({ kind, text });
    window.setTimeout(() => {
      setToast((curr) => (curr?.text === text ? null : curr));
    }, 3200);
  }, []);

  const loadAll = useCallback(async () => {
    try {
      const [setupData, layoutData] = await Promise.all([getSetupInfo(), getLayout()]);
      setInfo(setupData);
      setLayout(layoutData);
      setPortInput(String(setupData.port));
      setAutostart(setupData.autostart);
      setCustomIcons(setupData.customIcons ?? []);
      setActiveProfileId((prev) =>
        layoutData.profiles.some((p) => p.id === prev)
          ? prev
          : layoutData.activeProfileId || layoutData.profiles[0]?.id || '',
      );
      setSelectedTileId((prev) => prev ?? layoutData.profiles[0]?.pages[0]?.tiles[0]?.id ?? null);
    } catch (err) {
      showToast('err', err instanceof Error ? err.message : 'Failed to load Host Studio');
    }
  }, [showToast]);

  useEffect(() => {
    connect();
    void loadAll();
  }, [connect, loadAll]);

  const activeProfile = useMemo(() => {
    if (!layout || layout.profiles.length === 0) return null;
    return layout.profiles.find((p) => p.id === activeProfileId) ?? layout.profiles[0];
  }, [layout, activeProfileId]);

  const activeFolder =
    activeFolderId && activeProfile ? activeProfile.folders[activeFolderId] ?? null : null;
  const activePage = activeProfile?.pages[activePageIdx] ?? activeProfile?.pages[0] ?? null;

  const gridCols = activeFolder?.columns || activeProfile?.columns || 5;
  const gridRows = activeFolder?.rows || activeProfile?.rows || 3;
  const activeTiles = activeFolder ? activeFolder.tiles : activePage?.tiles ?? [];

  const selectedTile = useMemo(() => {
    if (!selectedTileId) return null;
    return activeTiles.find((t) => t.id === selectedTileId) ?? null;
  }, [activeTiles, selectedTileId]);

  const occupiedCells = useMemo(() => {
    const map = new Map<string, string>();
    if (activeFolder) {
      map.set('0,0', '__back__');
    }
    for (const tile of activeTiles) {
      const cs = Math.max(1, tile.colSpan || 1);
      const rs = Math.max(1, tile.rowSpan || 1);
      for (let r = tile.row; r < tile.row + rs; r++) {
        for (let c = tile.col; c < tile.col + cs; c++) {
          map.set(`${c},${r}`, tile.id);
        }
      }
    }
    return map;
  }, [activeFolder, activeTiles]);

  const updateLayoutDraft = (updater: (draft: DeckLayout) => DeckLayout) => {
    setLayout((prev) => {
      if (!prev) return prev;
      setDirty(true);
      return updater(structuredClone(prev));
    });
  };

  const mutateActiveTileList = (fn: (tiles: TileConfig[]) => TileConfig[]) => {
    if (!activeProfile) return;
    updateLayoutDraft((draft) => {
      const prof = draft.profiles.find((p) => p.id === activeProfile.id);
      if (!prof) return draft;
      if (activeFolderId && prof.folders[activeFolderId]) {
        prof.folders[activeFolderId].tiles = fn(prof.folders[activeFolderId].tiles);
      } else if (prof.pages[activePageIdx]) {
        prof.pages[activePageIdx].tiles = fn(prof.pages[activePageIdx].tiles);
      }
      return draft;
    });
  };

  const updateSelectedTile = (mutator: (tile: TileConfig) => void) => {
    if (!selectedTileId) return;
    mutateActiveTileList((tiles) => {
      const target = tiles.find((t) => t.id === selectedTileId);
      if (target) mutator(target);
      return tiles;
    });
  };

  const addTileAt = (col: number, row: number) => {
    if (activeFolder && col === 0 && row === 0) return;
    const id = `tile-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 6)}`;
    const newTile: TileConfig = {
      id,
      kind: 'action',
      label: 'New Action',
      sublabel: 'F19',
      icon: 'zap',
      col,
      row,
      colSpan: 1,
      rowSpan: 1,
      action: { kind: 'HOTKEY', keys: ['F19'] },
    };
    mutateActiveTileList((tiles) => [...tiles, newTile]);
    setSelectedTileId(id);
  };

  const deleteSelectedTile = () => {
    if (!selectedTileId) return;
    mutateActiveTileList((tiles) => tiles.filter((t) => t.id !== selectedTileId));
    setSelectedTileId(null);
  };

  // Drag-and-drop move or swap tiles seamlessly
  const handleDropOnCell = (targetCol: number, targetRow: number) => {
    setDragOverCell(null);
    if (!draggedTileId) return;
    if (activeFolder && targetCol === 0 && targetRow === 0) {
      setDraggedTileId(null);
      return;
    }

    mutateActiveTileList((tiles) => {
      const dragged = tiles.find((t) => t.id === draggedTileId);
      if (!dragged) return tiles;

      const occupantId = occupiedCells.get(`${targetCol},${targetRow}`);
      if (occupantId && occupantId !== dragged.id && occupantId !== '__back__') {
        const other = tiles.find((t) => t.id === occupantId);
        if (other) {
          const oldCol = dragged.col;
          const oldRow = dragged.row;
          dragged.col = other.col;
          dragged.row = other.row;
          other.col = oldCol;
          other.row = oldRow;
          // Clamp spans cleanly within grid bounds
          dragged.colSpan = Math.min(dragged.colSpan, gridCols - dragged.col);
          dragged.rowSpan = Math.min(dragged.rowSpan, gridRows - dragged.row);
          other.colSpan = Math.min(other.colSpan, gridCols - other.col);
          other.rowSpan = Math.min(other.rowSpan, gridRows - other.row);
          return tiles;
        }
      }

      dragged.col = targetCol;
      dragged.row = targetRow;
      dragged.colSpan = Math.min(dragged.colSpan, gridCols - targetCol);
      dragged.rowSpan = Math.min(dragged.rowSpan, gridRows - targetRow);
      return tiles;
    });

    setDraggedTileId(null);
  };

  // Cycle tile resize cleanly from the corner handle (1x1 -> 2x1 -> 2x2 -> 1x2 -> 1x1)
  const cycleTileSize = (tileId: string) => {
    mutateActiveTileList((tiles) => {
      const t = tiles.find((x) => x.id === tileId);
      if (!t) return tiles;
      const maxW = Math.max(1, gridCols - t.col);
      const maxH = Math.max(1, gridRows - t.row);
      if (t.colSpan === 1 && t.rowSpan === 1 && maxW >= 2) {
        t.colSpan = 2;
      } else if (t.colSpan === 2 && t.rowSpan === 1 && maxH >= 2) {
        t.rowSpan = 2;
      } else if (t.colSpan === 2 && t.rowSpan === 2) {
        t.colSpan = 1;
        t.rowSpan = 2;
      } else {
        t.colSpan = 1;
        t.rowSpan = 1;
      }
      return tiles;
    });
  };

  const addProfile = () => {
    const id = `profile-${Date.now().toString(36)}`;
    updateLayoutDraft((draft) => {
      draft.profiles.push({
        id,
        name: `Profile ${draft.profiles.length + 1}`,
        icon: 'layout-grid',
        columns: 5,
        rows: 3,
        autoSwitchProcesses: [],
        returnOnFocusLoss: false,
        pages: [{ id: `page-${Date.now().toString(36)}`, name: 'Main', tiles: [] }],
        folders: {},
      });
      return draft;
    });
    setActiveProfileId(id);
    setActivePageIdx(0);
    setActiveFolderId(null);
    setSelectedTileId(null);
  };

  const deleteProfile = (profileId: string) => {
    if (!layout || layout.profiles.length <= 1) return;
    updateLayoutDraft((draft) => {
      draft.profiles = draft.profiles.filter((p) => p.id !== profileId);
      if (draft.activeProfileId === profileId) {
        draft.activeProfileId = draft.profiles[0].id;
      }
      return draft;
    });
    const fallback = layout.profiles.find((p) => p.id !== profileId);
    if (fallback) {
      setActiveProfileId(fallback.id);
      setActivePageIdx(0);
      setActiveFolderId(null);
      setSelectedTileId(null);
    }
  };

  const createFolder = (name = 'New Folder', linkToTileId?: string) => {
    if (!activeProfile) return;
    const fid = `folder-${Date.now().toString(36)}`;
    updateLayoutDraft((draft) => {
      const prof = draft.profiles.find((p) => p.id === activeProfile.id);
      if (!prof) return draft;
      prof.folders[fid] = {
        id: fid,
        name,
        parentId: activeFolderId,
        columns: prof.columns,
        rows: prof.rows,
        tiles: [],
      };
      if (linkToTileId) {
        const list =
          activeFolderId && prof.folders[activeFolderId]
            ? prof.folders[activeFolderId].tiles
            : prof.pages[activePageIdx]?.tiles;
        const t = list?.find((x) => x.id === linkToTileId);
        if (t) t.folderId = fid;
      }
      return draft;
    });
    showToast('ok', `Created folder "${name}"`);
  };

  const deleteFolder = (folderId: string) => {
    if (!activeProfile) return;
    updateLayoutDraft((draft) => {
      const prof = draft.profiles.find((p) => p.id === activeProfile.id);
      if (prof) delete prof.folders[folderId];
      return draft;
    });
    if (activeFolderId === folderId) setActiveFolderId(null);
  };

  const addPage = () => {
    if (!activeProfile) return;
    updateLayoutDraft((draft) => {
      const prof = draft.profiles.find((p) => p.id === activeProfile.id);
      if (!prof) return draft;
      prof.pages.push({
        id: `page-${Date.now().toString(36)}`,
        name: `Page ${prof.pages.length + 1}`,
        tiles: [],
      });
      return draft;
    });
    setActiveFolderId(null);
    setActivePageIdx(activeProfile.pages.length);
    setSelectedTileId(null);
  };

  const handleSaveLayout = async () => {
    if (!layout) return;
    setSavingLayout(true);
    try {
      const saved = await saveLayout(layout);
      setLayout(saved);
      setLayoutLocal(saved);
      setDirty(false);
      showToast('ok', 'Layout saved and hot-reloaded on all connected tablets');
    } catch (err) {
      showToast('err', err instanceof Error ? err.message : 'Failed to save layout');
    } finally {
      setSavingLayout(false);
    }
  };

  const handleResetLayout = async () => {
    try {
      const fresh = await resetLayout();
      setLayout(fresh);
      setLayoutLocal(fresh);
      setActiveProfileId(fresh.activeProfileId);
      setActivePageIdx(0);
      setActiveFolderId(null);
      setSelectedTileId(fresh.profiles[0]?.pages[0]?.tiles[0]?.id ?? null);
      setDirty(false);
      showToast('ok', 'Restored DeckDaemon v3 default profiles');
    } catch (err) {
      showToast('err', err instanceof Error ? err.message : 'Reset failed');
    }
  };

  const handleExportBackup = async () => {
    try {
      const bundle = await exportBackup();
      const blob = new Blob([JSON.stringify(bundle, null, 2)], { type: 'application/json' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `deckdaemon-backup-${new Date().toISOString().slice(0, 10)}.json`;
      a.click();
      URL.revokeObjectURL(url);
      showToast('ok', 'Exported full backup bundle');
    } catch {
      showToast('err', 'Backup export failed');
    }
  };

  const handleImportBackup = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = async () => {
      try {
        const parsed = JSON.parse(String(reader.result ?? '{}'));
        await importBackup(parsed);
        await loadAll();
        setDirty(false);
        showToast('ok', 'Backup imported and pushed to tablets');
      } catch (err) {
        showToast('err', err instanceof Error ? err.message : 'Invalid backup JSON');
      }
    };
    reader.readAsText(file);
    e.target.value = '';
  };

  const handleSaveSystemSettings = async (e: React.FormEvent) => {
    e.preventDefault();
    setSavingSettings(true);
    try {
      const res = await updateSetupConfig({
        port: Number(portInput) || 8787,
        autostart,
        pin: pinInput.trim() || undefined,
      });
      setPinInput('');
      await loadAll();
      showToast(
        'ok',
        res.restartNeeded
          ? 'Settings saved. Restart DeckDaemon from tray to apply new port.'
          : 'Security & daemon settings saved',
      );
    } catch (err) {
      showToast('err', err instanceof Error ? err.message : 'Save failed');
    } finally {
      setSavingSettings(false);
    }
  };

  const copyText = async (key: string, value: string) => {
    try {
      await navigator.clipboard.writeText(value);
      setCopiedKey(key);
      window.setTimeout(() => setCopiedKey(null), 1500);
    } catch {
      showToast('err', 'Clipboard unavailable');
    }
  };

  const navItems: Array<{ id: StudioSection; label: string; icon: typeof LayoutGrid }> = [
    { id: 'editor', label: 'Deck Editor', icon: LayoutGrid },
    { id: 'profiles', label: 'Profiles & Auto-Switch', icon: Layers },
    { id: 'integrations', label: 'Integrations', icon: Sliders },
    { id: 'pairing', label: 'Devices & Pairing', icon: QrCode },
    { id: 'settings', label: 'Variables & Backup', icon: Settings },
  ];

  const foldersList = activeProfile ? Object.values(activeProfile.folders ?? {}) : [];

  return (
    <div className="flex h-screen flex-col overflow-hidden bg-[#09090B] text-[#F4F4F5]">
      {/* TOP STUDIO BAR */}
      <header className="flex h-12 shrink-0 items-center justify-between border-b border-[#1D1D24] bg-[#0D0D10] px-4">
        <div className="flex items-center gap-3">
          <button
            type="button"
            onClick={onNavigateDeck}
            className="inline-flex h-8 items-center gap-1.5 rounded-md border border-[#24242C] bg-[#141418] px-2.5 text-[12px] font-medium text-[#D4D4D8] hover:border-[#34343E] hover:text-white"
          >
            <ArrowLeft className="h-3.5 w-3.5 stroke-[1.6]" />
            Deck
          </button>
          <div className="h-4 w-px bg-[#22222A]" />
          <div className="flex items-center gap-2">
            <img src="/icon.svg" alt="" className="h-5 w-5 rounded" />
            <span className="text-[13px] font-semibold tracking-[-0.01em] text-[#F4F4F5]">
              DeckDaemon Studio
            </span>
            <span className="rounded border border-[#24242C] bg-[#141418] px-1.5 py-0.5 font-mono text-[10px] text-[#71717A]">
              v{info?.version ?? '3.0.0'}
            </span>
          </div>
        </div>

        <div className="flex items-center gap-3">
          <div className="hidden items-center gap-2 font-mono text-[11px] text-[#71717A] md:flex">
            <span className="h-1.5 w-1.5 rounded-full bg-emerald-500" />
            <span>{info ? `${info.lanIp}:${info.port}` : '…'}</span>
            <span>·</span>
            <span>{info?.connectedClients ?? 0} live</span>
          </div>

          {section === 'editor' && (
            <button
              type="button"
              disabled={savingLayout}
              onClick={() => void handleSaveLayout()}
              className={`inline-flex h-8 items-center gap-1.5 rounded-md px-3.5 text-[12px] font-medium transition-colors ${
                dirty
                  ? 'bg-[#3B82F6] text-white hover:bg-[#2563EB]'
                  : 'border border-[#282832] bg-[#16161C] text-[#D4D4D8] hover:border-[#383846]'
              }`}
            >
              <Save className="h-3.5 w-3.5 stroke-[1.7]" />
              {savingLayout ? 'Saving…' : dirty ? 'Save & Push' : 'Saved'}
            </button>
          )}
        </div>
      </header>

      {/* 3-PANE STUDIO WORKSPACE */}
      <div className="flex min-h-0 flex-1 overflow-hidden">
        {/* LEFT SIDEBAR: Navigation + Profile & Folder Tree */}
        <aside className="flex w-60 shrink-0 flex-col border-r border-[#1D1D24] bg-[#0C0C0F]">
          <nav className="space-y-0.5 p-2.5">
            {navItems.map((item) => {
              const Icon = item.icon;
              const active = section === item.id;
              return (
                <button
                  key={item.id}
                  type="button"
                  onClick={() => setSection(item.id)}
                  className={`flex h-9 w-full items-center gap-2.5 rounded-md px-2.5 text-[12px] font-medium transition-colors ${
                    active
                      ? 'bg-[#1A1A22] text-[#F4F4F5]'
                      : 'text-[#8B8B96] hover:bg-white/[0.03] hover:text-[#E4E4E7]'
                  }`}
                >
                  <Icon className="h-4 w-4 stroke-[1.6]" />
                  <span className="truncate">{item.label}</span>
                </button>
              );
            })}
          </nav>

          <div className="mx-3 border-t border-[#1B1B22]" />

          {/* Profile & Folder Tree */}
          <div className="flex min-h-0 flex-1 flex-col overflow-y-auto p-3">
            <div className="mb-2 flex items-center justify-between">
              <span className="text-[11px] font-medium text-[#71717A]">Profiles & Folders</span>
              <button
                type="button"
                onClick={addProfile}
                title="New Profile"
                className="rounded p-1 text-[#71717A] hover:bg-[#18181F] hover:text-white"
              >
                <Plus className="h-3.5 w-3.5" />
              </button>
            </div>

            <div className="space-y-1">
              {layout?.profiles.map((prof) => {
                const isSelectedProf = prof.id === activeProfile?.id;
                const profFolders = Object.values(prof.folders ?? {});
                return (
                  <div key={prof.id} className="space-y-0.5">
                    <button
                      type="button"
                      onClick={() => {
                        setActiveProfileId(prof.id);
                        setActivePageIdx(0);
                        setActiveFolderId(null);
                        setSelectedTileId(prof.pages[0]?.tiles[0]?.id ?? null);
                        if (section !== 'editor' && section !== 'profiles') setSection('editor');
                      }}
                      className={`flex w-full items-center justify-between rounded-md px-2.5 py-1.5 text-left text-[12px] transition-colors ${
                        isSelectedProf && !activeFolderId
                          ? 'bg-[#1D1D26] font-medium text-[#F4F4F5]'
                          : 'text-[#A1A1AA] hover:bg-white/[0.03] hover:text-[#F4F4F5]'
                      }`}
                    >
                      <span className="truncate">{prof.name}</span>
                      {prof.autoSwitchProcesses.length > 0 && (
                        <span className="rounded bg-emerald-500/15 px-1 font-mono text-[9px] text-emerald-400">
                          AUTO
                        </span>
                      )}
                    </button>

                    {/* Nested folders tree under active profile */}
                    {isSelectedProf && (
                      <div className="ml-3 space-y-0.5 border-l border-[#1E1E26] pl-2">
                        {profFolders.map((folder) => {
                          const isFolderActive = activeFolderId === folder.id;
                          return (
                            <div
                              key={folder.id}
                              className="group flex items-center justify-between gap-1"
                            >
                              <button
                                type="button"
                                onClick={() => {
                                  setActiveFolderId(folder.id);
                                  setSelectedTileId(folder.tiles[0]?.id ?? null);
                                  setSection('editor');
                                }}
                                className={`flex min-w-0 flex-1 items-center gap-1.5 rounded px-2 py-1 text-left text-[11px] transition-colors ${
                                  isFolderActive
                                    ? 'bg-[#20202A] font-medium text-[#F4F4F5]'
                                    : 'text-[#71717A] hover:text-[#D4D4D8]'
                                }`}
                              >
                                <Folder className="h-3 w-3 shrink-0" />
                                <span className="truncate">{folder.name}</span>
                              </button>
                              <button
                                type="button"
                                onClick={() => deleteFolder(folder.id)}
                                title="Delete folder"
                                className="hidden p-1 text-[#52525B] hover:text-[#E11D48] group-hover:block"
                              >
                                <Trash2 className="h-3 w-3" />
                              </button>
                            </div>
                          );
                        })}
                        <button
                          type="button"
                          onClick={() => createFolder(`Folder ${profFolders.length + 1}`)}
                          className="flex w-full items-center gap-1.5 rounded px-2 py-1 text-[11px] text-[#52525B] hover:text-[#A1A1AA]"
                        >
                          <FolderPlus className="h-3 w-3" />
                          <span>New folder</span>
                        </button>
                      </div>
                    )}
                  </div>
                );
              })}
            </div>
          </div>

          {/* Footer quick status & creator watermark */}
          <div className="flex items-center justify-between gap-2 border-t border-[#1B1B22] px-3 py-2 font-mono text-[10px] text-[#52525B]">
            <span className="truncate">Focus: {focusedProcess || '—'}</span>
            <a
              href="https://github.com/kyleusdev"
              target="_blank"
              rel="noreferrer"
              className="shrink-0 text-[#52525B] transition-colors hover:text-[#A1A1AA]"
              title="github.com/kyleusdev"
            >
              @kyleusdev
            </a>
          </div>
        </aside>

        {/* CENTER WORKSPACE */}
        <main className="min-w-0 flex-1 overflow-y-auto p-5">
          {/* SECTION 1: DRAG-AND-DROP DECK EDITOR */}
          {section === 'editor' && layout && activeProfile && (
            <div className="mx-auto flex max-w-4xl flex-col gap-4">
              {/* Breadcrumb / Page Tabs / Grid Dimensions */}
              <div className="flex flex-wrap items-center justify-between gap-3 rounded-[10px] border border-[#222227] bg-[#111114] px-3.5 py-2.5">
                {activeFolder ? (
                  <div className="flex items-center gap-2 text-[12px]">
                    <button
                      type="button"
                      onClick={() => {
                        setActiveFolderId(null);
                        setSelectedTileId(activePage?.tiles[0]?.id ?? null);
                      }}
                      className="text-[#A1A1AA] hover:text-white"
                    >
                      {activeProfile.name}
                    </button>
                    <ChevronRight className="h-3.5 w-3.5 text-[#52525B]" />
                    <input
                      type="text"
                      value={activeFolder.name}
                      onChange={(e) => {
                        const name = e.target.value;
                        updateLayoutDraft((d) => {
                          const p = d.profiles.find((x) => x.id === activeProfile.id);
                          if (p?.folders[activeFolder.id]) p.folders[activeFolder.id].name = name;
                          return d;
                        });
                      }}
                      className="h-7 rounded border border-[#24242C] bg-[#09090B] px-2 text-[12px] font-medium text-[#F4F4F5] focus:border-[#3B82F6] focus:outline-none"
                    />
                  </div>
                ) : (
                  <div className="flex flex-wrap items-center gap-1.5">
                    {activeProfile.pages.map((p, idx) => (
                      <button
                        key={p.id}
                        type="button"
                        onClick={() => {
                          setActivePageIdx(idx);
                          setSelectedTileId(p.tiles[0]?.id ?? null);
                        }}
                        className={`h-7 rounded-md border px-2.5 text-[12px] font-medium transition-colors ${
                          idx === activePageIdx
                            ? 'border-[#34343E] bg-[#1B1B24] text-[#F4F4F5]'
                            : 'border-transparent text-[#71717A] hover:text-[#D4D4D8]'
                        }`}
                      >
                        {p.name}
                      </button>
                    ))}
                    <button
                      type="button"
                      onClick={addPage}
                      title="Add page"
                      className="inline-flex h-7 w-7 items-center justify-center rounded-md border border-[#24242C] text-[#A1A1AA] hover:border-[#3B82F6] hover:text-white"
                    >
                      <Plus className="h-3.5 w-3.5" />
                    </button>
                  </div>
                )}

                <div className="flex items-center gap-3 text-[12px]">
                  <label className="flex items-center gap-1.5 text-[#71717A]">
                    Cols
                    <input
                      type="number"
                      min={2}
                      max={8}
                      value={gridCols}
                      onChange={(e) => {
                        const cols = Math.max(2, Math.min(8, Number(e.target.value) || 5));
                        updateLayoutDraft((d) => {
                          const p = d.profiles.find((x) => x.id === activeProfile.id);
                          if (!p) return d;
                          if (activeFolderId && p.folders[activeFolderId]) {
                            p.folders[activeFolderId].columns = cols;
                          } else {
                            p.columns = cols;
                          }
                          return d;
                        });
                      }}
                      className="h-7 w-12 rounded border border-[#24242C] bg-[#09090B] px-1.5 font-mono text-[#F4F4F5]"
                    />
                  </label>
                  <label className="flex items-center gap-1.5 text-[#71717A]">
                    Rows
                    <input
                      type="number"
                      min={2}
                      max={6}
                      value={gridRows}
                      onChange={(e) => {
                        const rows = Math.max(2, Math.min(6, Number(e.target.value) || 3));
                        updateLayoutDraft((d) => {
                          const p = d.profiles.find((x) => x.id === activeProfile.id);
                          if (!p) return d;
                          if (activeFolderId && p.folders[activeFolderId]) {
                            p.folders[activeFolderId].rows = rows;
                          } else {
                            p.rows = rows;
                          }
                          return d;
                        });
                      }}
                      className="h-7 w-12 rounded border border-[#24242C] bg-[#09090B] px-1.5 font-mono text-[#F4F4F5]"
                    />
                  </label>
                  <button
                    type="button"
                    onClick={() => void handleResetLayout()}
                    className="inline-flex h-7 items-center gap-1 rounded border border-[#24242C] px-2 text-[11px] text-[#A1A1AA] hover:border-[#34343E] hover:text-white"
                  >
                    <RotateCcw className="h-3 w-3" />
                    Reset
                  </button>
                </div>
              </div>

              {/* DRAG-AND-DROP INTERACTIVE DECK GRID CANVAS */}
              <div className="rounded-[12px] border border-[#222227] bg-[#0B0B0E] p-4 shadow-inner">
                <div
                  className="grid gap-2.5"
                  style={{
                    gridTemplateColumns: `repeat(${gridCols}, minmax(0, 1fr))`,
                    gridTemplateRows: `repeat(${gridRows}, minmax(98px, 118px))`,
                  }}
                >
                  {/* Automatic Back slot in Folder Edit view */}
                  {activeFolder && (
                    <div
                      style={{ gridColumn: '1 / span 1', gridRow: '1 / span 1' }}
                      className="flex flex-col items-center justify-center gap-1 rounded-[10px] border border-dashed border-[#2F2F3B] bg-[#121218] text-[#71717A]"
                    >
                      <ArrowLeft className="h-4 w-4" />
                      <span className="text-[11px] font-medium">Back (Auto)</span>
                    </div>
                  )}

                  {/* Empty Drop / Add Cells */}
                  {Array.from({ length: gridRows }).map((_, r) =>
                    Array.from({ length: gridCols }).map((__, c) => {
                      const key = `${c},${r}`;
                      if (occupiedCells.has(key)) return null;
                      const isOver = dragOverCell === key;
                      return (
                        <button
                          key={`empty-${key}`}
                          type="button"
                          onClick={() => addTileAt(c, r)}
                          onDragOver={(e) => {
                            e.preventDefault();
                            setDragOverCell(key);
                          }}
                          onDragLeave={() => setDragOverCell((cur) => (cur === key ? null : cur))}
                          onDrop={(e) => {
                            e.preventDefault();
                            handleDropOnCell(c, r);
                          }}
                          style={{ gridColumn: c + 1, gridRow: r + 1 }}
                          className={`group flex flex-col items-center justify-center gap-1 rounded-[10px] border border-dashed border-[#1E1E26] bg-[#09090B]/60 text-[#3F3F46] transition-colors hover:border-[#34343E] hover:bg-[#121216] hover:text-[#A1A1AA] ${
                            isOver ? 'studio-drop-target' : ''
                          }`}
                        >
                          <Plus className="h-4 w-4 stroke-[1.5]" />
                          <span className="font-mono text-[10px] opacity-0 group-hover:opacity-100">
                            {c},{r}
                          </span>
                        </button>
                      );
                    }),
                  )}

                  {/* Configured Tiles (Draggable, Swappable, Resizable) */}
                  {activeTiles.map((tile) => {
                    if (activeFolder && tile.col === 0 && tile.row === 0) return null;
                    const fallbackIconName =
                      tile.kind === 'clock'
                        ? 'clock'
                        : tile.kind === 'weather'
                          ? 'cloud-sun'
                          : tile.kind === 'volume'
                            ? 'volume-2'
                            : tile.kind === 'system'
                              ? 'cpu'
                              : tile.kind === 'media'
                                ? 'music'
                                : tile.kind === 'aiAgent'
                                  ? 'bot'
                                  : tile.kind === 'folder'
                                    ? 'folder-open'
                                    : tile.kind === 'http'
                                      ? 'webhook'
                                      : 'command';
                    const Icon = getTileIcon(tile.icon || fallbackIconName);
                    const isSelected = tile.id === selectedTileId;
                    const key = `${tile.col},${tile.row}`;
                    const isOver = dragOverCell === key && draggedTileId !== tile.id;
                    const cs = Math.max(1, Math.min(tile.colSpan || 1, gridCols - tile.col));
                    const rs = Math.max(1, Math.min(tile.rowSpan || 1, gridRows - tile.row));

                    return (
                      <div
                        key={tile.id}
                        draggable
                        onDragStart={(e) => {
                          setDraggedTileId(tile.id);
                          e.dataTransfer.effectAllowed = 'move';
                        }}
                        onDragEnd={() => {
                          setDraggedTileId(null);
                          setDragOverCell(null);
                        }}
                        onDragOver={(e) => {
                          e.preventDefault();
                          setDragOverCell(key);
                        }}
                        onDragLeave={() => setDragOverCell((cur) => (cur === key ? null : cur))}
                        onDrop={(e) => {
                          e.preventDefault();
                          handleDropOnCell(tile.col, tile.row);
                        }}
                        onClick={() => setSelectedTileId(tile.id)}
                        onDoubleClick={() => {
                          if (tile.kind === 'folder' && tile.folderId) {
                            setActiveFolderId(tile.folderId);
                            setSelectedTileId(null);
                          }
                        }}
                        style={{
                          gridColumn: `${tile.col + 1} / span ${cs}`,
                          gridRow: `${tile.row + 1} / span ${rs}`,
                          backgroundColor: tile.bgColor || undefined,
                          borderColor: !isSelected && tile.accentColor ? tile.accentColor : undefined,
                        }}
                        className={`group relative flex cursor-grab flex-col items-center justify-center gap-1.5 overflow-hidden rounded-[10px] border border-[#24242C] bg-[#131317] px-2.5 py-2 text-center transition-all active:cursor-grabbing ${
                          isSelected ? 'studio-tile-selected bg-[#181820]' : 'hover:border-[#343440]'
                        } ${isOver ? 'studio-drop-target' : ''}`}
                      >
                        <span className="absolute top-1.5 left-2 inline-flex items-center gap-0.5 font-mono text-[9px] text-[#52525B]">
                          <GripVertical className="h-2.5 w-2.5" />
                          {cs}×{rs}
                        </span>
                        <span className="absolute top-1.5 right-2 font-mono text-[9px] text-[#52525B]">
                          {tile.kind}
                        </span>

                        {tile.customIcon ? (
                          <img
                            src={`/api/icons/${encodeURIComponent(tile.customIcon)}`}
                            alt=""
                            className="h-6 w-6 object-contain"
                          />
                        ) : (
                          <Icon
                            style={tile.accentColor ? { color: tile.accentColor } : undefined}
                            className="h-5 w-5 stroke-[1.5] text-[#E4E4E7]"
                          />
                        )}
                        <span className="max-w-full truncate text-[12px] font-medium text-[#F4F4F5]">
                          {tile.label}
                        </span>
                        {tile.sublabel && (
                          <span className="max-w-full truncate font-mono text-[10px] text-[#71717A]">
                            {tile.sublabel}
                          </span>
                        )}

                        {/* Quick resize handle in bottom-right corner */}
                        <button
                          type="button"
                          title="Cycle tile span size"
                          onClick={(e) => {
                            e.stopPropagation();
                            cycleTileSize(tile.id);
                          }}
                          className="absolute right-1 bottom-1 flex h-5 w-5 items-center justify-center rounded bg-black/50 font-mono text-[9px] text-[#A1A1AA] opacity-0 transition-opacity hover:bg-[#3B82F6] hover:text-white group-hover:opacity-100"
                        >
                          ⤢
                        </button>
                      </div>
                    );
                  })}
                </div>

                <div className="mt-3 flex flex-wrap items-center justify-between gap-2 text-[11px] text-[#71717A]">
                  <span>
                    Drag tiles to move or swap · Click empty cell to add · Click bottom-right ⤢ to resize · Double-click folder tile to edit contents
                  </span>
                  {!activeFolder && foldersList.length > 0 && (
                    <span className="font-mono text-[10px] text-[#52525B]">
                      {foldersList.length} nested folder{foldersList.length === 1 ? '' : 's'}
                    </span>
                  )}
                </div>
              </div>
            </div>
          )}

          {/* SECTION 2: PROFILES & AUTO-SWITCH RULES */}
          {section === 'profiles' && layout && activeProfile && (
            <div className="mx-auto max-w-4xl space-y-5">
              <div className="flex flex-wrap items-center justify-between gap-3">
                <div>
                  <h2 className="text-[16px] font-medium text-[#F4F4F5]">
                    Profiles & Active Window Auto-Switching
                  </h2>
                  <p className="text-[12px] text-[#71717A]">
                    Bind Windows executable names so your tablet automatically switches profiles when an IDE or game gains focus.
                  </p>
                </div>
                <div className="flex shrink-0 gap-2">
                  <button
                    type="button"
                    onClick={addProfile}
                    className="inline-flex h-8 shrink-0 items-center gap-1.5 whitespace-nowrap rounded-md border border-[#262630] bg-[#16161C] px-3 text-[12px] text-[#F4F4F5] hover:border-[#3B82F6]"
                  >
                    <Plus className="h-3.5 w-3.5 shrink-0" />
                    New Profile
                  </button>
                  <button
                    type="button"
                    onClick={() => void handleSaveLayout()}
                    className="inline-flex h-8 shrink-0 items-center gap-1.5 whitespace-nowrap rounded-md bg-[#F4F4F5] px-3.5 text-[12px] font-medium text-[#09090B]"
                  >
                    <Save className="h-3.5 w-3.5 shrink-0" />
                    Save Changes
                  </button>
                </div>
              </div>

              <div className="rounded-[12px] border border-[#222227] bg-[#111114] p-5 space-y-4">
                <div className="flex flex-wrap items-center justify-between gap-3 border-b border-[#1D1D24] pb-4">
                  <div className="flex items-center gap-3">
                    <input
                      type="text"
                      value={activeProfile.name}
                      onChange={(e) => {
                        const name = e.target.value;
                        updateLayoutDraft((d) => {
                          const p = d.profiles.find((x) => x.id === activeProfile.id);
                          if (p) p.name = name;
                          return d;
                        });
                      }}
                      className="h-9 w-56 rounded-md border border-[#24242C] bg-[#09090B] px-3 text-[14px] font-medium text-[#F4F4F5]"
                    />
                    <span className="font-mono text-[11px] text-[#71717A]">
                      {activeProfile.columns}×{activeProfile.rows} · {activeProfile.pages.length} pages
                    </span>
                  </div>
                  {layout.profiles.length > 1 && (
                    <button
                      type="button"
                      onClick={() => deleteProfile(activeProfile.id)}
                      className="inline-flex h-8 items-center gap-1.5 rounded-md border border-[#24242C] px-2.5 text-[12px] text-[#A1A1AA] hover:border-[#E11D48]/60 hover:text-[#E11D48]"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                      Delete Profile
                    </button>
                  )}
                </div>

                {/* Process Rules */}
                <div className="space-y-3">
                  <div className="text-[12px] font-medium text-[#D4D4D8]">
                    Auto-Switch Process Rules
                  </div>

                  <div className="flex gap-2">
                    <input
                      type="text"
                      value={newProcessRule}
                      onChange={(e) => setNewProcessRule(e.target.value)}
                      onKeyDown={(e) => {
                        if (e.key === 'Enter' && newProcessRule.trim()) {
                          e.preventDefault();
                          const proc = newProcessRule.trim();
                          updateLayoutDraft((d) => {
                            const p = d.profiles.find((x) => x.id === activeProfile.id);
                            if (p && !p.autoSwitchProcesses.includes(proc)) {
                              p.autoSwitchProcesses.push(proc);
                            }
                            return d;
                          });
                          setNewProcessRule('');
                        }
                      }}
                      placeholder="e.g. Code.exe, Antigravity.exe, cs2.exe"
                      className="h-9 flex-1 rounded-md border border-[#24242C] bg-[#09090B] px-3 font-mono text-[12px] text-[#F4F4F5]"
                    />
                    <button
                      type="button"
                      onClick={() => {
                        if (!newProcessRule.trim()) return;
                        const proc = newProcessRule.trim();
                        updateLayoutDraft((d) => {
                          const p = d.profiles.find((x) => x.id === activeProfile.id);
                          if (p && !p.autoSwitchProcesses.includes(proc)) {
                            p.autoSwitchProcesses.push(proc);
                          }
                          return d;
                        });
                        setNewProcessRule('');
                      }}
                      className="h-9 rounded-md border border-[#262630] bg-[#16161C] px-3 text-[12px] text-[#F4F4F5] hover:border-[#3B82F6]"
                    >
                      Add Process
                    </button>
                  </div>

                  {/* Active rules */}
                  <div className="flex flex-wrap gap-1.5">
                    {activeProfile.autoSwitchProcesses.length === 0 ? (
                      <span className="text-[12px] text-[#71717A]">
                        Manual switching only (no process rules bound).
                      </span>
                    ) : (
                      activeProfile.autoSwitchProcesses.map((proc) => (
                        <span
                          key={proc}
                          className="inline-flex items-center gap-1.5 rounded-full border border-[#2A2A35] bg-[#16161E] px-2.5 py-1 font-mono text-[11px] text-[#E4E4E7]"
                        >
                          {proc}
                          <button
                            type="button"
                            onClick={() =>
                              updateLayoutDraft((d) => {
                                const p = d.profiles.find((x) => x.id === activeProfile.id);
                                if (p) {
                                  p.autoSwitchProcesses = p.autoSwitchProcesses.filter(
                                    (x) => x !== proc,
                                  );
                                }
                                return d;
                              })
                            }
                            className="text-[#71717A] hover:text-[#E11D48]"
                          >
                            ×
                          </button>
                        </span>
                      ))
                    )}
                  </div>

                  {/* Quick Suggestions */}
                  <div className="pt-1">
                    <span className="mb-1.5 block text-[11px] text-[#71717A]">Quick add common apps & games</span>
                    <div className="flex flex-wrap gap-1.5">
                      {AUTO_SWITCH_SUGGESTIONS.map((exe) => (
                        <button
                          key={exe}
                          type="button"
                          onClick={() =>
                            updateLayoutDraft((d) => {
                              const p = d.profiles.find((x) => x.id === activeProfile.id);
                              if (p && !p.autoSwitchProcesses.includes(exe)) {
                                p.autoSwitchProcesses.push(exe);
                              }
                              return d;
                            })
                          }
                          className="rounded border border-[#202028] bg-[#0B0B0E] px-2 py-0.5 font-mono text-[10px] text-[#A1A1AA] hover:border-[#3B82F6] hover:text-white"
                        >
                          + {exe}
                        </button>
                      ))}
                    </div>
                  </div>

                  <label className="flex cursor-pointer items-center justify-between rounded-lg border border-[#1E1E25] bg-[#0B0B0E] px-3.5 py-3">
                    <div>
                      <div className="text-[13px] font-medium text-[#F4F4F5]">
                        Return to default profile when app loses focus
                      </div>
                      <div className="text-[11px] text-[#71717A]">
                        Automatically fall back to the first profile when switching away
                      </div>
                    </div>
                    <input
                      type="checkbox"
                      checked={activeProfile.returnOnFocusLoss}
                      onChange={(e) => {
                        const checked = e.target.checked;
                        updateLayoutDraft((d) => {
                          const p = d.profiles.find((x) => x.id === activeProfile.id);
                          if (p) p.returnOnFocusLoss = checked;
                          return d;
                        });
                      }}
                      className="h-4 w-4 accent-[#3B82F6]"
                    />
                  </label>
                </div>
              </div>
            </div>
          )}

          {/* SECTION 3: INTEGRATIONS */}
          {section === 'integrations' && info && (
            <IntegrationsPanel info={info} onReload={loadAll} onToast={showToast} />
          )}

          {/* SECTION 4: DEVICES & PAIRING QR */}
          {section === 'pairing' && (
            <div className="mx-auto grid max-w-4xl grid-cols-1 gap-6 md:grid-cols-[310px_1fr]">
              <div className="flex flex-col items-center rounded-[12px] border border-[#222227] bg-[#111114] p-6 text-center">
                <div
                  className="overflow-hidden rounded-lg border border-[#222227] bg-[#111114] p-2"
                  dangerouslySetInnerHTML={{ __html: info?.qrSvg ?? '' }}
                />
                <p className="mt-4 text-[13px] font-medium text-[#F4F4F5]">Scan with tablet or phone</p>
                <p className="mt-1 text-[12px] text-[#71717A]">
                  Connect over your local Wi-Fi network — zero cloud relays.
                </p>
              </div>

              <div className="flex flex-col gap-4">
                <div className="rounded-[12px] border border-[#222227] bg-[#111114] p-5">
                  <h2 className="text-[14px] font-medium text-[#F4F4F5]">Local network address</h2>
                  <div className="mt-3 flex items-center gap-2">
                    <code className="flex-1 rounded-lg border border-[#222227] bg-[#09090B] px-3 py-2 font-mono text-[13px] text-[#E4E4E7]">
                      {info?.deckUrl ?? 'Detecting LAN IP…'}
                    </code>
                    <button
                      type="button"
                      onClick={() => info && void copyText('deckUrl', info.deckUrl)}
                      className="inline-flex h-9 items-center gap-1.5 rounded-lg border border-[#24242C] bg-[#16161C] px-3 text-[12px] font-medium text-[#D4D4D8] hover:border-[#34343E]"
                    >
                      {copiedKey === 'deckUrl' ? (
                        <Check className="h-3.5 w-3.5 text-emerald-500" />
                      ) : (
                        <Copy className="h-3.5 w-3.5" />
                      )}
                      Copy
                    </button>
                  </div>

                  <dl className="mt-5 grid grid-cols-2 gap-4 border-t border-[#1D1D22] pt-4 text-[12px]">
                    <div>
                      <dt className="text-[#71717A]">Connected decks</dt>
                      <dd className="mt-0.5 font-mono text-[14px] text-[#F4F4F5]">
                        {info?.connectedClients ?? 0}
                      </dd>
                    </div>
                    <div>
                      <dt className="text-[#71717A]">LAN PIN protection</dt>
                      <dd className="mt-0.5 font-mono text-[14px] text-[#F4F4F5]">
                        {info?.pinEnabled ? 'Enabled' : 'Open on LAN'}
                      </dd>
                    </div>
                    <div className="col-span-2">
                      <dt className="text-[#71717A]">Config directory</dt>
                      <dd className="mt-0.5 truncate font-mono text-[12px] text-[#A1A1AA]">
                        {info?.configDir ?? '—'}
                      </dd>
                    </div>
                  </dl>
                </div>

                <div className="rounded-[12px] border border-[#222227] bg-[#111114] p-5">
                  <h2 className="text-[14px] font-medium text-[#F4F4F5]">
                    Install as full-screen tablet PWA
                  </h2>
                  <ol className="mt-2.5 space-y-1.5 text-[13px] leading-relaxed text-[#A1A1AA]">
                    <li>1. Open the LAN URL in Safari (iPad/iPhone) or Chrome (Android).</li>
                    <li>2. Tap <span className="text-[#F4F4F5]">Share → Add to Home Screen</span> or <span className="text-[#F4F4F5]">Install App</span>.</li>
                    <li>3. Launch from the home screen for standalone landscape mode + automatic Screen Wake Lock.</li>
                  </ol>
                </div>
              </div>
            </div>
          )}

          {/* SECTION 5: VARIABLES, SECURITY & BACKUP */}
          {section === 'settings' && (
            <div className="mx-auto max-w-4xl space-y-6 pb-8">
              <div className="grid grid-cols-1 gap-6 lg:grid-cols-2">
                {/* Security & Daemon */}
                <form
                  onSubmit={(e) => void handleSaveSystemSettings(e)}
                  className="flex flex-col justify-between gap-4 rounded-[12px] border border-[#222227] bg-[#111114] p-5"
                >
                  <div className="space-y-4">
                    <div>
                      <h3 className="text-[14px] font-medium text-[#F4F4F5]">Security & Daemon</h3>
                      <p className="text-[12px] text-[#71717A]">
                        Protect LAN devices with an optional 4–6 digit PIN. Localhost stays unlocked.
                      </p>
                    </div>

                    <div className="space-y-1.5">
                      <label className="text-[12px] text-[#A1A1AA]">
                        {info?.pinEnabled ? 'Replace LAN PIN (enabled)' : 'Set LAN PIN (optional)'}
                      </label>
                      <div className="flex gap-2">
                        <input
                          type="password"
                          inputMode="numeric"
                          maxLength={6}
                          value={pinInput}
                          onChange={(e) => setPinInput(e.target.value.replace(/\D/g, ''))}
                          placeholder={info?.pinEnabled ? 'Enter new PIN' : 'e.g. 4829'}
                          className="h-9 flex-1 rounded-md border border-[#24242C] bg-[#09090B] px-3 font-mono tracking-widest text-[#F4F4F5]"
                        />
                        {info?.pinEnabled && (
                          <button
                            type="button"
                            onClick={async () => {
                              await updateSetupConfig({ clearPin: true });
                              await loadAll();
                              showToast('ok', 'PIN disabled');
                            }}
                            className="h-9 rounded-md border border-[#24242C] px-3 text-[12px] text-[#A1A1AA] hover:text-[#E11D48]"
                          >
                            Disable
                          </button>
                        )}
                      </div>
                    </div>

                    <div className="space-y-1.5">
                      <label className="text-[12px] text-[#A1A1AA]">Server Port</label>
                      <input
                        type="number"
                        min={1024}
                        max={65535}
                        value={portInput}
                        onChange={(e) => setPortInput(e.target.value)}
                        className="h-9 w-32 rounded-md border border-[#24242C] bg-[#09090B] px-3 font-mono text-[#F4F4F5]"
                      />
                    </div>

                    <label className="flex cursor-pointer items-center justify-between rounded-lg border border-[#1E1E25] bg-[#09090B] px-3.5 py-2.5">
                      <div>
                        <div className="text-[13px] font-medium text-[#F4F4F5]">
                          Start with Windows
                        </div>
                        <div className="text-[11px] text-[#71717A]">
                          Launch silently in the system tray at sign-in
                        </div>
                      </div>
                      <input
                        type="checkbox"
                        checked={autostart}
                        onChange={(e) => setAutostart(e.target.checked)}
                        className="h-4 w-4 accent-[#3B82F6]"
                      />
                    </label>
                  </div>

                  <div className="flex justify-end border-t border-[#1D1D24] pt-3">
                    <button
                      type="submit"
                      disabled={savingSettings}
                      className="inline-flex h-9 items-center gap-2 rounded-lg bg-[#F4F4F5] px-4 text-[12px] font-medium text-[#09090B]"
                    >
                      <Save className="h-3.5 w-3.5" />
                      {savingSettings ? 'Saving…' : 'Save Settings'}
                    </button>
                  </div>
                </form>

                {/* Backup Export & Import */}
                <section className="flex flex-col justify-between gap-4 rounded-[12px] border border-[#222227] bg-[#111114] p-5">
                  <div className="space-y-3">
                    <div>
                      <h3 className="text-[14px] font-medium text-[#F4F4F5]">Backup & Portability</h3>
                      <p className="text-[12px] text-[#71717A]">
                        Export your profiles, nested folders, variables, weather config, and custom icons into a single portable JSON bundle.
                      </p>
                    </div>
                    <div className="grid grid-cols-2 gap-3 pt-2">
                      <button
                        type="button"
                        onClick={() => void handleExportBackup()}
                        className="flex h-20 flex-col items-center justify-center gap-1.5 rounded-lg border border-[#262630] bg-[#14141A] text-[12px] font-medium text-[#F4F4F5] hover:border-[#3B82F6]"
                      >
                        <Download className="h-4 w-4" />
                        Export Bundle
                      </button>

                      <input
                        ref={importInputRef}
                        type="file"
                        accept=".json,application/json"
                        onChange={handleImportBackup}
                        className="hidden"
                      />
                      <button
                        type="button"
                        onClick={() => importInputRef.current?.click()}
                        className="flex h-20 flex-col items-center justify-center gap-1.5 rounded-lg border border-[#262630] bg-[#14141A] text-[12px] font-medium text-[#F4F4F5] hover:border-[#3B82F6]"
                      >
                        <Upload className="h-4 w-4" />
                        Import Bundle
                      </button>
                    </div>
                  </div>
                  <p className="font-mono text-[11px] text-[#71717A]">
                    Secrets (Discord Client Secret & AI API keys) are excluded from exports for safety.
                  </p>
                </section>
              </div>

              {/* LIVE REACTIVE VARIABLES ENGINE */}
              <section className="rounded-[12px] border border-[#222227] bg-[#111114] p-5">
                <div className="flex items-center gap-2">
                  <Braces className="h-4 w-4 text-emerald-400" />
                  <div>
                    <h3 className="text-[14px] font-medium text-[#F4F4F5]">
                      Reactive Variables Engine
                    </h3>
                    <p className="text-[12px] text-[#71717A]">
                      Use any variable inside tile labels/sublabels with {'{variable.name}'} or in Dynamic Variable State rules.
                    </p>
                  </div>
                </div>

                {/* Add Custom Variable */}
                <div className="mt-4 flex flex-wrap gap-2">
                  <input
                    type="text"
                    value={newVarName}
                    onChange={(e) => setNewVarName(e.target.value)}
                    placeholder="custom.status"
                    className="h-8 w-48 rounded-md border border-[#24242C] bg-[#09090B] px-2.5 font-mono text-[12px] text-[#F4F4F5]"
                  />
                  <input
                    type="text"
                    value={newVarVal}
                    onChange={(e) => setNewVarVal(e.target.value)}
                    placeholder="value"
                    className="h-8 flex-1 rounded-md border border-[#24242C] bg-[#09090B] px-2.5 font-mono text-[12px] text-[#F4F4F5]"
                  />
                  <button
                    type="button"
                    onClick={async () => {
                      if (!newVarName.trim()) return;
                      await setCustomVariable(newVarName.trim(), newVarVal);
                      setNewVarName('');
                      setNewVarVal('');
                      await loadAll();
                      showToast('ok', 'Custom variable saved');
                    }}
                    className="h-8 rounded-md border border-[#262630] bg-[#16161C] px-3 text-[12px] text-[#F4F4F5] hover:border-emerald-500"
                  >
                    Set Variable
                  </button>
                </div>

                <div className="mt-4 grid max-h-64 grid-cols-1 gap-1.5 overflow-y-auto pr-1 sm:grid-cols-2">
                  {Object.entries(liveVariables)
                    .sort(([a], [b]) => a.localeCompare(b))
                    .map(([k, v]) => {
                      const isCustom = info ? k in info.customVariables : false;
                      return (
                        <div
                          key={k}
                          className="flex items-center justify-between gap-2 rounded-md border border-[#1C1C23] bg-[#0B0B0E] px-2.5 py-1.5 text-[11px]"
                        >
                          <span className="var-chip truncate rounded px-1.5 py-0.5 font-mono text-[10px]">
                            {`{${k}}`}
                          </span>
                          <div className="flex min-w-0 items-center gap-2">
                            <span className="truncate font-mono text-[#D4D4D8]">{v || '""'}</span>
                            {isCustom && (
                              <button
                                type="button"
                                onClick={async () => {
                                  await deleteCustomVariable(k);
                                  await loadAll();
                                }}
                                className="text-[#52525B] hover:text-[#E11D48]"
                              >
                                ×
                              </button>
                            )}
                          </div>
                        </div>
                      );
                    })}
                </div>
              </section>

              {/* Subtle creator watermark footer */}
              <footer className="flex flex-wrap items-center justify-between gap-2 border-t border-[#1A1A21] pt-4 text-[11px] text-[#52525B]">
                <span>
                  Built by{' '}
                  <a
                    href="https://github.com/kyleusdev"
                    target="_blank"
                    rel="noreferrer"
                    className="font-medium text-[#A1A1AA] transition-colors hover:text-[#F4F4F5]"
                  >
                    kyleusdev
                  </a>
                </span>
                <a
                  href="https://github.com/kyleusdev/rust-deck"
                  target="_blank"
                  rel="noreferrer"
                  className="font-mono text-[11px] text-[#71717A] transition-colors hover:text-[#F4F4F5]"
                >
                  github.com/kyleusdev/rust-deck
                </a>
              </footer>
            </div>
          )}
        </main>

        {/* RIGHT INSPECTOR (Visible in Deck Editor mode) */}
        {section === 'editor' && layout && activeProfile && (
          <aside className="w-[348px] shrink-0 overflow-y-auto border-l border-[#1D1D24] bg-[#0E0E12] p-4">
            {selectedTile ? (
              <TileInspector
                tile={selectedTile}
                profile={activeProfile}
                allProfiles={layout.profiles}
                maxCols={gridCols}
                maxRows={gridRows}
                aiProviders={info?.aiProviders ?? []}
                audioDevices={
                  liveAudioDevices.length > 0 ? liveAudioDevices : info?.audioDevices ?? []
                }
                audioSessions={
                  liveAudioSessions.length > 0 ? liveAudioSessions : info?.audioSessions ?? []
                }
                customIcons={customIcons}
                onCustomIconsChanged={setCustomIcons}
                onChange={updateSelectedTile}
                onCreateFolderForTile={(tileId, name) => createFolder(name, tileId)}
                onEnterFolder={(fid) => {
                  setActiveFolderId(fid);
                  setSelectedTileId(null);
                }}
                onDelete={deleteSelectedTile}
                onToast={showToast}
              />
            ) : (
              <div className="flex h-full flex-col items-center justify-center text-center">
                <p className="text-[13px] font-medium text-[#A1A1AA]">No tile selected</p>
                <p className="mt-1 max-w-[220px] text-[12px] text-[#71717A]">
                  Select any tile on the canvas to configure its action, variables, or icon — or click an empty slot to add one.
                </p>
              </div>
            )}
          </aside>
        )}
      </div>

      {/* STUDIO TOAST */}
      {toast && (
        <div className="fixed right-5 bottom-5 z-50">
          <div
            className={`flex items-center gap-2 rounded-lg border px-3.5 py-2.5 text-[12px] shadow-xl ${
              toast.kind === 'ok'
                ? 'border-white/10 bg-[#14141A] text-[#F4F4F5]'
                : 'border-[#E11D48] bg-[#2A1215] text-[#FFE4E6]'
            }`}
          >
            <span
              className={`h-1.5 w-1.5 rounded-full ${
                toast.kind === 'ok' ? 'bg-emerald-500' : 'bg-[#E11D48]'
              }`}
            />
            {toast.text}
          </div>
        </div>
      )}
    </div>
  );
}
