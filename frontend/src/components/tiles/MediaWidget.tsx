import { Disc3, Pause, Play, SkipBack, SkipForward } from 'lucide-react';
import { getStoredToken } from '../../lib/api';
import { useDeckStore } from '../../store/useDeckStore';
import type { TileConfig } from '../../types/deck';

interface MediaWidgetProps {
  tile: TileConfig;
}

export function MediaWidget({ tile }: MediaWidgetProps) {
  const media = useDeckStore((s) => s.media);
  const sendAction = useDeckStore((s) => s.sendAction);
  const token = useDeckStore((s) => s.token);

  const isLarge = tile.rowSpan >= 2;
  const isPlaying = media.status === 'Playing';
  const hasTrack = Boolean(media.title?.trim());

  const activeToken = token || getStoredToken();
  const coverUrl = media.coverHash
    ? `/api/media/cover?h=${encodeURIComponent(media.coverHash)}${
        activeToken ? `&token=${encodeURIComponent(activeToken)}` : ''
      }`
    : null;

  const trigger =
    (kind: 'MEDIA_PREVIOUS' | 'MEDIA_PLAY_PAUSE' | 'MEDIA_NEXT') =>
    (e: React.PointerEvent | React.MouseEvent) => {
      e.stopPropagation();
      if (typeof navigator !== 'undefined' && 'vibrate' in navigator) {
        try {
          navigator.vibrate(6);
        } catch {
          // ignore
        }
      }
      sendAction({ kind });
    };

  return (
    <div className="deck-tile relative flex h-full w-full flex-col justify-between overflow-hidden rounded-[10px] p-3.5 sm:p-4">
      {coverUrl && (
        <>
          <img
            src={coverUrl}
            alt=""
            aria-hidden="true"
            className="pointer-events-none absolute inset-0 h-full w-full scale-125 object-cover opacity-25 blur-2xl saturate-75"
          />
          <div
            aria-hidden="true"
            className="pointer-events-none absolute inset-0 bg-gradient-to-t from-[#09090B]/95 via-[#0E0E12]/75 to-[#09090B]/60"
          />
        </>
      )}

      <div
        className={`relative z-10 flex min-w-0 items-center gap-3 ${
          isLarge ? 'flex-1 items-start pt-1' : ''
        }`}
      >
        <div
          className={`relative flex shrink-0 items-center justify-center overflow-hidden rounded-lg border border-white/10 bg-[#18181D] ${
            isLarge ? 'h-16 w-16 sm:h-20 sm:w-20' : 'h-11 w-11 sm:h-12 sm:w-12'
          }`}
        >
          {coverUrl ? (
            <img
              src={coverUrl}
              alt={media.album || media.title}
              className="h-full w-full object-cover"
            />
          ) : (
            <Disc3 className="h-5 w-5 stroke-[1.4] text-[#52525B]" />
          )}
        </div>

        <div className="flex min-w-0 flex-1 flex-col justify-center gap-0.5">
          <div className="flex items-center gap-1.5">
            <span
              className={`h-1.5 w-1.5 shrink-0 rounded-full ${
                isPlaying ? 'bg-emerald-500' : 'bg-[#3F3F46]'
              }`}
            />
            <span className="truncate text-[11px] font-medium text-[#71717A]">
              {isPlaying ? 'Playing' : media.status === 'Paused' ? 'Paused' : 'Idle'}
            </span>
          </div>

          <p
            className={`truncate font-medium tracking-[-0.015em] text-[#F4F4F5] ${
              isLarge ? 'mt-1 text-[16px] sm:text-[18px]' : 'text-[13px] sm:text-[14px]'
            }`}
          >
            {hasTrack ? media.title : 'No active media'}
          </p>

          <p className="truncate text-[12px] text-[#A1A1AA]">
            {hasTrack ? media.artist || media.album || 'Unknown artist' : 'Start playback on PC'}
          </p>
        </div>
      </div>

      <div
        className={`relative z-10 mt-2 flex items-center justify-between gap-2 border-t border-white/[0.06] pt-2.5 ${
          isLarge ? 'pb-0.5' : ''
        }`}
        onPointerDown={(e) => e.stopPropagation()}
      >
        <button
          type="button"
          onClick={trigger('MEDIA_PREVIOUS')}
          aria-label="Previous track"
          className="flex h-9 flex-1 items-center justify-center rounded-lg border border-transparent bg-white/[0.03] text-[#D4D4D8] transition-all duration-100 hover:border-[#2A2A32] hover:bg-white/[0.06] active:scale-95 active:bg-[#18181D]"
        >
          <SkipBack className="h-4 w-4 stroke-[1.6]" />
        </button>

        <button
          type="button"
          onClick={trigger('MEDIA_PLAY_PAUSE')}
          aria-label={isPlaying ? 'Pause' : 'Play'}
          className="flex h-9 flex-[1.35] items-center justify-center rounded-lg border border-[#2C2C35] bg-[#1A1A20]/90 text-[#F4F4F5] transition-all duration-100 hover:border-[#3F3F4A] active:scale-95 active:bg-[#23232B]"
        >
          {isPlaying ? (
            <Pause className="h-4 w-4 stroke-[1.7]" />
          ) : (
            <Play className="h-4 w-4 translate-x-[1px] stroke-[1.7]" />
          )}
        </button>

        <button
          type="button"
          onClick={trigger('MEDIA_NEXT')}
          aria-label="Next track"
          className="flex h-9 flex-1 items-center justify-center rounded-lg border border-transparent bg-white/[0.03] text-[#D4D4D8] transition-all duration-100 hover:border-[#2A2A32] hover:bg-white/[0.06] active:scale-95 active:bg-[#18181D]"
        >
          <SkipForward className="h-4 w-4 stroke-[1.6]" />
        </button>
      </div>
    </div>
  );
}
