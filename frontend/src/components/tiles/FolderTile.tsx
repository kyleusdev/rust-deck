import { useRef, useState } from 'react';
import { FolderOpen } from 'lucide-react';
import { getTileIcon } from '../../lib/icons';
import { useDeckStore } from '../../store/useDeckStore';
import type { TileConfig } from '../../types/deck';

interface FolderTileProps {
  tile: TileConfig;
}

export function FolderTile({ tile }: FolderTileProps) {
  const openFolder = useDeckStore((s) => s.openFolder);
  const layout = useDeckStore((s) => s.layout);
  const activeProfileId = useDeckStore((s) => s.activeProfileId);

  const [pressed, setPressed] = useState(false);
  const downPos = useRef<{ x: number; y: number } | null>(null);

  const profile =
    layout?.profiles.find((p) => p.id === activeProfileId) ?? layout?.profiles[0] ?? null;
  const folder = tile.folderId ? profile?.folders?.[tile.folderId] ?? null : null;
  const Icon = tile.icon ? getTileIcon(tile.icon) : FolderOpen;

  const enterFolder = () => {
    if (!tile.folderId) return;
    if (typeof navigator !== 'undefined' && 'vibrate' in navigator) {
      try {
        navigator.vibrate(8);
      } catch {
        // ignore
      }
    }
    openFolder(tile.folderId);
  };

  return (
    <button
      type="button"
      style={tile.bgColor ? { backgroundColor: tile.bgColor } : undefined}
      onPointerDown={(e) => {
        downPos.current = { x: e.clientX, y: e.clientY };
        setPressed(true);
      }}
      onPointerMove={(e) => {
        if (!downPos.current) return;
        if (
          Math.abs(e.clientX - downPos.current.x) > 14 ||
          Math.abs(e.clientY - downPos.current.y) > 14
        ) {
          downPos.current = null;
          setPressed(false);
        }
      }}
      onPointerUp={() => {
        if (downPos.current) {
          downPos.current = null;
          setPressed(false);
          enterFolder();
        } else {
          setPressed(false);
        }
      }}
      onPointerCancel={() => {
        downPos.current = null;
        setPressed(false);
      }}
      onPointerLeave={() => {
        downPos.current = null;
        setPressed(false);
      }}
      className={`deck-tile relative flex h-full w-full flex-col items-center justify-center gap-2 overflow-hidden rounded-[10px] px-3 py-2.5 text-center focus:outline-none ${
        pressed ? 'deck-tile-pressed' : ''
      }`}
    >
      <span className="pointer-events-none absolute top-0 left-3 h-[2px] w-7 rounded-b bg-[#3F3F4A]" />

      {folder && (
        <span className="absolute top-2 right-2.5 font-mono text-[10px] text-[#52525B] tabular-nums">
          {folder.tiles.length}
        </span>
      )}

      <Icon
        style={tile.accentColor ? { color: tile.accentColor } : undefined}
        className="h-6 w-6 shrink-0 stroke-[1.5] text-[#D4D4D8] sm:h-7 sm:w-7"
      />

      <div className="flex max-w-full flex-col items-center gap-0.5">
        <span className="max-w-full truncate text-[13px] font-medium leading-tight text-[#F4F4F5] sm:text-[14px]">
          {tile.label}
        </span>
        <span className="max-w-full truncate font-mono text-[10px] text-[#71717A]">
          {tile.sublabel || 'Folder'}
        </span>
      </div>
    </button>
  );
}
