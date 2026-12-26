import { useEffect, useRef } from 'react';
import { ArrowLeft } from 'lucide-react';
import { useDeckStore } from '../store/useDeckStore';
import { TileRenderer } from './tiles/TileRenderer';

export function DeckGrid() {
  const layout = useDeckStore((s) => s.layout);
  const activeProfileId = useDeckStore((s) => s.activeProfileId);
  const activePageIndex = useDeckStore((s) => s.activePageIndex);
  const folderStack = useDeckStore((s) => s.folderStack);
  const setActivePageIndex = useDeckStore((s) => s.setActivePageIndex);
  const popFolder = useDeckStore((s) => s.popFolder);

  const swipeStart = useRef<{ x: number; y: number } | null>(null);

  const profile =
    layout?.profiles.find((p) => p.id === activeProfileId) ?? layout?.profiles[0] ?? null;
  const activeFolderId = folderStack[folderStack.length - 1] ?? null;
  const activeFolder = activeFolderId ? profile?.folders?.[activeFolderId] ?? null : null;

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (!profile) return;
      if (e.key === 'Escape' && folderStack.length > 0) {
        popFolder();
        return;
      }
      if (folderStack.length === 0) {
        if (e.key === 'ArrowRight') setActivePageIndex(activePageIndex + 1);
        else if (e.key === 'ArrowLeft') setActivePageIndex(activePageIndex - 1);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [activePageIndex, folderStack.length, popFolder, profile, setActivePageIndex]);

  if (!profile || profile.pages.length === 0) {
    return (
      <div className="flex flex-1 items-center justify-center p-6">
        <div className="flex items-center gap-2.5 text-[13px] text-[#71717A]">
          <span className="h-1.5 w-1.5 animate-pulse rounded-full bg-[#52525B]" />
          Loading deck layout…
        </div>
      </div>
    );
  }

  const cols = activeFolder?.columns || profile.columns;
  const rows = activeFolder?.rows || profile.rows;
  const page = profile.pages[activePageIndex] ?? profile.pages[0];
  const tiles = activeFolder ? activeFolder.tiles : page.tiles;
  const viewKey = activeFolder ? `folder-${activeFolder.id}` : `${profile.id}-${page.id}`;

  const handlePointerDown = (e: React.PointerEvent) => {
    swipeStart.current = { x: e.clientX, y: e.clientY };
  };

  const handlePointerUp = (e: React.PointerEvent) => {
    if (!swipeStart.current) return;
    const dx = e.clientX - swipeStart.current.x;
    const dy = e.clientY - swipeStart.current.y;
    swipeStart.current = null;

    if (Math.abs(dx) > 56 && Math.abs(dx) > Math.abs(dy) * 1.4) {
      if (activeFolder) {
        if (dx > 0) popFolder();
      } else {
        if (dx < 0 && activePageIndex < profile.pages.length - 1) {
          setActivePageIndex(activePageIndex + 1);
        } else if (dx > 0 && activePageIndex > 0) {
          setActivePageIndex(activePageIndex - 1);
        }
      }
    }
  };

  return (
    <main
      onPointerDown={handlePointerDown}
      onPointerUp={handlePointerUp}
      onPointerCancel={() => {
        swipeStart.current = null;
      }}
      className="flex-1 overflow-hidden p-3 sm:p-4"
    >
      <div
        key={viewKey}
        className="animate-folder-enter grid h-full w-full gap-2.5 sm:gap-3"
        style={{
          gridTemplateColumns: `repeat(${cols}, minmax(0, 1fr))`,
          gridTemplateRows: `repeat(${rows}, minmax(0, 1fr))`,
        }}
      >
        {/* Automatic Back tile in slot (0,0) inside nested folders */}
        {activeFolder && (
          <div style={{ gridColumn: '1 / span 1', gridRow: '1 / span 1' }} className="min-h-0 min-w-0">
            <button
              type="button"
              onClick={popFolder}
              className="deck-tile flex h-full w-full flex-col items-center justify-center gap-2 rounded-[10px] border-[#2C2C35] bg-[#141419] px-3 py-2 text-center active:scale-[0.96]"
            >
              <ArrowLeft className="h-6 w-6 stroke-[1.6] text-[#E4E4E7]" />
              <div className="flex flex-col items-center">
                <span className="text-[13px] font-medium text-[#F4F4F5]">Back</span>
                <span className="font-mono text-[10px] text-[#71717A]">{activeFolder.name}</span>
              </div>
            </button>
          </div>
        )}

        {tiles.map((tile) => {
          // Avoid overlapping the automatic Back slot (0,0) in folder views
          if (activeFolder && tile.col === 0 && tile.row === 0) return null;

          const colStart = Math.max(1, tile.col + 1);
          const rowStart = Math.max(1, tile.row + 1);
          const colSpan = Math.max(1, Math.min(tile.colSpan || 1, cols - tile.col));
          const rowSpan = Math.max(1, Math.min(tile.rowSpan || 1, rows - tile.row));

          return (
            <div
              key={tile.id}
              className="min-h-0 min-w-0"
              style={{
                gridColumn: `${colStart} / span ${colSpan}`,
                gridRow: `${rowStart} / span ${rowSpan}`,
              }}
            >
              <TileRenderer tile={tile} />
            </div>
          );
        })}
      </div>
    </main>
  );
}
