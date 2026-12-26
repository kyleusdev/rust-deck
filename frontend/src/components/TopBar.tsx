import { useEffect, useRef, useState } from 'react';
import {
  ChevronDown,
  Maximize2,
  Minimize2,
  Pin,
  PinOff,
  SlidersHorizontal,
  Sun,
} from 'lucide-react';
import { useDeckStore } from '../store/useDeckStore';

interface TopBarProps {
  wakeLockActive: boolean;
  onOpenSetup: () => void;
}

export function TopBar({ wakeLockActive, onOpenSetup }: TopBarProps) {
  const connectionStatus = useDeckStore((s) => s.connectionStatus);
  const layout = useDeckStore((s) => s.layout);
  const activeProfileId = useDeckStore((s) => s.activeProfileId);
  const profilePinned = useDeckStore((s) => s.profilePinned);
  const activePageIndex = useDeckStore((s) => s.activePageIndex);
  const folderStack = useDeckStore((s) => s.folderStack);
  const setActivePageIndex = useDeckStore((s) => s.setActivePageIndex);
  const switchProfile = useDeckStore((s) => s.switchProfile);
  const toggleProfilePin = useDeckStore((s) => s.toggleProfilePin);
  const resetFolders = useDeckStore((s) => s.resetFolders);

  const [timeStr, setTimeStr] = useState(() => formatClock(new Date()));
  const [isFullscreen, setIsFullscreen] = useState(false);
  const [profileMenuOpen, setProfileMenuOpen] = useState(false);
  const menuRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    const id = window.setInterval(() => setTimeStr(formatClock(new Date())), 10_000);
    return () => window.clearInterval(id);
  }, []);

  useEffect(() => {
    const onFsChange = () => setIsFullscreen(Boolean(document.fullscreenElement));
    document.addEventListener('fullscreenchange', onFsChange);
    return () => document.removeEventListener('fullscreenchange', onFsChange);
  }, []);

  useEffect(() => {
    if (!profileMenuOpen) return;
    const onDown = (e: PointerEvent) => {
      if (menuRef.current && !menuRef.current.contains(e.target as Node)) {
        setProfileMenuOpen(false);
      }
    };
    window.addEventListener('pointerdown', onDown);
    return () => window.removeEventListener('pointerdown', onDown);
  }, [profileMenuOpen]);

  const toggleFullscreen = async () => {
    try {
      if (!document.fullscreenElement) {
        await document.documentElement.requestFullscreen();
      } else {
        await document.exitFullscreen();
      }
    } catch {
      // ignore unsupported standalone browsers
    }
  };

  const profiles = layout?.profiles ?? [];
  const activeProfile = profiles.find((p) => p.id === activeProfileId) ?? profiles[0] ?? null;
  const pages = activeProfile?.pages ?? [];
  const activeFolderId = folderStack[folderStack.length - 1] ?? null;
  const activeFolder = activeFolderId ? activeProfile?.folders?.[activeFolderId] ?? null : null;

  const dotClass =
    connectionStatus === 'connected'
      ? 'bg-emerald-500'
      : connectionStatus === 'reconnecting'
        ? 'bg-amber-500 animate-pulse'
        : 'bg-zinc-600';

  return (
    <header className="relative z-30 flex h-10 shrink-0 items-center justify-between border-b border-[#18181D] bg-[#09090B] px-3.5 sm:px-5">
      {/* Left: Connection dot + Profile selector + Auto-switch Pin lock + Folder breadcrumb */}
      <div className="flex min-w-0 items-center gap-2" ref={menuRef}>
        <span
          className={`h-1.5 w-1.5 shrink-0 rounded-full ${dotClass}`}
          aria-label={connectionStatus}
        />

        <div className="relative">
          <button
            type="button"
            onClick={() => setProfileMenuOpen((v) => !v)}
            className="flex h-7 items-center gap-1.5 rounded-md px-1.5 text-[12px] font-medium tracking-[-0.01em] text-[#D4D4D8] transition-colors hover:bg-[#16161B] hover:text-[#F4F4F5]"
          >
            <span className="max-w-[120px] truncate">{activeProfile?.name ?? 'Deck'}</span>
            {profiles.length > 1 && (
              <ChevronDown className="h-3 w-3 stroke-[1.7] text-[#71717A]" />
            )}
          </button>

          {profileMenuOpen && profiles.length > 0 && (
            <div className="absolute top-9 left-0 z-50 min-w-[172px] rounded-lg border border-white/10 bg-[#121216] p-1 shadow-xl">
              {profiles.map((p) => {
                const selected = p.id === activeProfile?.id;
                return (
                  <button
                    key={p.id}
                    type="button"
                    onClick={() => {
                      switchProfile(p.id);
                      setProfileMenuOpen(false);
                    }}
                    className={`flex w-full items-center justify-between rounded-md px-2.5 py-1.5 text-left text-[12px] transition-colors ${
                      selected
                        ? 'bg-[#1F1F27] font-medium text-[#F4F4F5]'
                        : 'text-[#A1A1AA] hover:bg-white/[0.04] hover:text-[#F4F4F5]'
                    }`}
                  >
                    <span className="truncate">{p.name}</span>
                    {p.autoSwitchProcesses.length > 0 && (
                      <span className="ml-2 font-mono text-[9px] text-[#71717A]">AUTO</span>
                    )}
                  </button>
                );
              })}
            </div>
          )}
        </div>

        <button
          type="button"
          onClick={toggleProfilePin}
          title={profilePinned ? 'Profile pinned (auto-switch paused)' : 'Auto-switch active'}
          aria-label={profilePinned ? 'Unpin profile' : 'Pin profile'}
          className={`flex h-6 w-6 items-center justify-center rounded-md transition-colors ${
            profilePinned
              ? 'bg-amber-500/15 text-amber-400'
              : 'text-[#52525B] hover:bg-[#16161B] hover:text-[#A1A1AA]'
          }`}
        >
          {profilePinned ? (
            <Pin className="h-3 w-3 stroke-[1.8]" />
          ) : (
            <PinOff className="h-3 w-3 stroke-[1.6]" />
          )}
        </button>

        {activeFolder && (
          <>
            <span className="text-[11px] text-[#3F3F46]">/</span>
            <button
              type="button"
              onClick={resetFolders}
              className="truncate text-[12px] font-medium text-[#A1A1AA] hover:text-[#F4F4F5]"
            >
              {activeFolder.name}
            </button>
          </>
        )}
      </div>

      {/* Center: Page indicator dots */}
      <nav className="flex items-center gap-1.5" aria-label="Deck pages">
        {!activeFolder &&
          pages.map((page, idx) => {
            const active = idx === activePageIndex;
            return (
              <button
                key={page.id}
                type="button"
                onClick={() => setActivePageIndex(idx)}
                aria-label={`Switch to ${page.name}`}
                title={page.name}
                className="flex h-6 items-center justify-center px-1 focus:outline-none"
              >
                <span
                  className={`block h-1 rounded-full transition-all duration-150 ${
                    active ? 'w-4 bg-[#E4E4E7]' : 'w-1 bg-[#3F3F46] hover:bg-[#71717A]'
                  }`}
                />
              </button>
            );
          })}
      </nav>

      {/* Right: Wake Lock, Clock, Studio, Fullscreen */}
      <div className="flex items-center gap-2.5">
        {wakeLockActive && (
          <span
            className="hidden items-center text-[#52525B] sm:inline-flex"
            title="Screen Wake Lock active"
          >
            <Sun className="h-3 w-3 stroke-[1.6]" />
          </span>
        )}

        <time className="font-mono text-[12px] tracking-tight text-[#A1A1AA] tabular-nums">
          {timeStr}
        </time>

        <div className="h-3 w-px bg-[#1E1E24]" />

        <button
          type="button"
          onClick={onOpenSetup}
          title="Host Studio (/setup)"
          aria-label="Open Host Studio"
          className="flex h-7 w-7 items-center justify-center rounded-md text-[#71717A] transition-colors hover:bg-[#16161B] hover:text-[#E4E4E7] active:scale-95"
        >
          <SlidersHorizontal className="h-3.5 w-3.5 stroke-[1.6]" />
        </button>

        <button
          type="button"
          onClick={toggleFullscreen}
          title={isFullscreen ? 'Exit fullscreen' : 'Fullscreen'}
          aria-label={isFullscreen ? 'Exit fullscreen' : 'Enter fullscreen'}
          className="flex h-7 w-7 items-center justify-center rounded-md text-[#71717A] transition-colors hover:bg-[#16161B] hover:text-[#E4E4E7] active:scale-95"
        >
          {isFullscreen ? (
            <Minimize2 className="h-3.5 w-3.5 stroke-[1.6]" />
          ) : (
            <Maximize2 className="h-3.5 w-3.5 stroke-[1.6]" />
          )}
        </button>
      </div>
    </header>
  );
}

function formatClock(d: Date): string {
  return d.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', hour12: false });
}
